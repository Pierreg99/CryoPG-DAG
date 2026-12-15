"""Transactional SQLite journal for trusted local hosts; no external services."""
from contextlib import contextmanager
import hashlib
import json
import re
import sqlite3

SCHEMA_VERSION = 2
MAX_TASKS = 10_000
MAX_EVENTS = 200_000
ID = re.compile(r"[A-Za-z0-9_.-]{1,128}\Z")
TRANSITIONS = {
    "pending": frozenset(("running", "cancelled", "blocked")),
    "running": frozenset(("pending", "succeeded", "failed", "cancelled")),
    "succeeded": frozenset(), "failed": frozenset(),
    "cancelled": frozenset(), "blocked": frozenset(),
}
V1 = (
    "CREATE TABLE runs (id TEXT PRIMARY KEY NOT NULL)",
    """CREATE TABLE tasks (
      run_id TEXT NOT NULL REFERENCES runs(id), id TEXT NOT NULL,
      state TEXT NOT NULL CHECK(state IN ('pending','running','succeeded','failed','cancelled','blocked')),
      revision INTEGER NOT NULL CHECK(revision>=0), PRIMARY KEY(run_id,id))""",
    """CREATE TABLE events (
      seq INTEGER PRIMARY KEY, run_id TEXT NOT NULL, event_id TEXT NOT NULL,
      task_id TEXT NOT NULL, prior_revision INTEGER NOT NULL CHECK(prior_revision>=0),
      next_state TEXT NOT NULL,
      UNIQUE(run_id,event_id), UNIQUE(run_id,task_id,prior_revision),
      FOREIGN KEY(run_id,task_id) REFERENCES tasks(run_id,id))""",
    "CREATE INDEX events_run_seq ON events(run_id,seq)",
)
V2 = (
    """CREATE TABLE checkpoints (
      run_id TEXT PRIMARY KEY REFERENCES runs(id), sequence INTEGER NOT NULL CHECK(sequence>=0),
      payload TEXT NOT NULL, sha256 TEXT NOT NULL)""",
)


class StoreError(Exception):
    pass


def checked_id(value):
    if not isinstance(value, str) or not ID.fullmatch(value):
        raise StoreError("invalid identifier")
    return value


def canonical(value):
    return json.dumps(value, ensure_ascii=True, sort_keys=True, separators=(",", ":"))


class Store:
    """One connection per owner thread. Caller owns the filesystem and authorization.

    A running task after a crash is unresolved, never automatically restarted.
    Event idempotency is local to this database/run, not exactly-once side effects.
    """
    def __init__(self, path):
        self.db = sqlite3.connect(path, timeout=1.0, isolation_level=None)
        try:
            self.db.execute("PRAGMA foreign_keys=ON")
            # Refuse unknown schema before any persistent mode change.
            version = self.db.execute("PRAGMA user_version").fetchone()[0]
            if version not in (0, 1, 2):
                raise StoreError("unsupported schema version")
            self.db.execute("PRAGMA journal_mode=WAL")
            self.db.execute("PRAGMA synchronous=FULL")
            with self._transaction():
                version = self.db.execute("PRAGMA user_version").fetchone()[0]
                if version == 0:
                    if self.db.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").fetchone():
                        raise StoreError("unversioned nonempty database")
                    for statement in V1:
                        self.db.execute(statement)
                    self.db.execute("PRAGMA user_version=1")
                    version = 1
                if version == 1:
                    for statement in V2:
                        self.db.execute(statement)
                    self.db.execute("PRAGMA user_version=2")
                elif version != 2:
                    raise StoreError("unsupported schema version")
        except BaseException:
            self.db.close()
            raise

    def close(self):
        self.db.close()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    @contextmanager
    def _transaction(self, mode="IMMEDIATE"):
        self.db.execute("BEGIN " + mode)
        try:
            yield
            self.db.execute("COMMIT")
        except BaseException:
            if self.db.in_transaction:
                self.db.execute("ROLLBACK")
            raise

    def create_run(self, run, task_ids):
        checked_id(run)
        tasks = set()
        for index, task in enumerate(task_ids):
            if index >= MAX_TASKS:
                raise StoreError("task limit")
            checked_id(task)
            if task in tasks:
                raise StoreError("duplicate task")
            tasks.add(task)
        with self._transaction():
            if self.db.execute("SELECT 1 FROM runs WHERE id=?", (run,)).fetchone():
                raise StoreError("run already exists")
            self.db.execute("INSERT INTO runs(id) VALUES(?)", (run,))
            self.db.executemany("INSERT INTO tasks VALUES(?,?,'pending',0)",
                                ((run, task) for task in sorted(tasks)))

    def transition(self, run, task, event, expected_revision, next_state):
        """Atomically compare revision, validate transition, append event and update state.

        Identical event replays return the original result, even after later transitions.
        A reused event ID with different arguments fails closed.
        """
        for value in (run, task, event):
            checked_id(value)
        if type(expected_revision) is not int or not 0 <= expected_revision < MAX_EVENTS:
            raise StoreError("invalid revision")
        if not isinstance(next_state, str) or next_state not in TRANSITIONS:
            raise StoreError("invalid state")
        with self._transaction():
            existing = self.db.execute(
                "SELECT task_id,prior_revision,next_state FROM events WHERE run_id=? AND event_id=?",
                (run, event)).fetchone()
            if existing is not None:
                if existing != (task, expected_revision, next_state):
                    raise StoreError("idempotency conflict")
                return expected_revision + 1
            row = self.db.execute(
                "SELECT state,revision FROM tasks WHERE run_id=? AND id=?", (run, task)).fetchone()
            if row is None or row[1] != expected_revision:
                raise StoreError("unknown task or stale revision")
            if next_state not in TRANSITIONS[row[0]]:
                raise StoreError("invalid transition")
            count = self.db.execute("SELECT COUNT(*) FROM events WHERE run_id=?", (run,)).fetchone()[0]
            if count >= MAX_EVENTS:
                raise StoreError("event limit")
            self.db.execute(
                "INSERT INTO events(run_id,event_id,task_id,prior_revision,next_state) VALUES(?,?,?,?,?)",
                (run, event, task, expected_revision, next_state))
            self.db.execute("UPDATE tasks SET state=?,revision=? WHERE run_id=? AND id=?",
                            (next_state, expected_revision + 1, run, task))
            return expected_revision + 1

    def _snapshot(self, run):
        if not self.db.execute("SELECT 1 FROM runs WHERE id=?", (run,)).fetchone():
            raise StoreError("unknown run")
        rows = self.db.execute(
            "SELECT id,state,revision FROM tasks WHERE run_id=? ORDER BY id LIMIT ?", (run, MAX_TASKS+1)).fetchall()
        if len(rows) > MAX_TASKS:
            raise StoreError("task limit")
        return {task: [state, rev] for task, state, rev in rows}

    def snapshot(self, run):
        checked_id(run)
        with self._transaction("DEFERRED"):
            return self._snapshot(run)

    def checkpoint(self, run):
        checked_id(run)
        with self._transaction():
            data = self._snapshot(run)
            seq = self.db.execute("SELECT COALESCE(MAX(seq),0) FROM events WHERE run_id=?", (run,)).fetchone()[0]
            payload = canonical({"version": 1, "run": run, "sequence": seq, "tasks": data})
            digest = hashlib.sha256(payload.encode("utf-8")).hexdigest()
            self.db.execute("""INSERT INTO checkpoints VALUES(?,?,?,?)
              ON CONFLICT(run_id) DO UPDATE SET sequence=excluded.sequence,payload=excluded.payload,sha256=excluded.sha256""",
                            (run, seq, payload, digest))
            return digest

    def recover(self, run):
        """Replay the bounded journal, verify checkpoint and materialized state.

        No task is dispatched. Unresolved running tasks require external fencing.
        A checksum detects accidental inconsistency; it is not authentication.
        """
        checked_id(run)
        with self._transaction("DEFERRED"):
            current = self._snapshot(run)
            replayed = {task: ["pending", 0] for task in current}
            cp = self.db.execute(
                "SELECT sequence,payload,sha256 FROM checkpoints WHERE run_id=?", (run,)).fetchone()
            if cp:
                seq, payload, digest = cp
                if not isinstance(payload, str) or len(payload) > 4_000_000:
                    raise StoreError("checkpoint size")
                if hashlib.sha256(payload.encode("utf-8")).hexdigest() != digest:
                    raise StoreError("checkpoint checksum mismatch")
                expected = lambda at: canonical({"version": 1, "run": run, "sequence": at, "tasks": replayed})
                if seq == 0 and payload != expected(0):
                    raise StoreError("checkpoint replay mismatch")
            seen = cp is None or cp[0] == 0
            rows = self.db.execute(
                "SELECT seq,task_id,prior_revision,next_state FROM events WHERE run_id=? ORDER BY seq LIMIT ?",
                (run, MAX_EVENTS+1))
            for index, (seq, task, rev, state) in enumerate(rows):
                if index >= MAX_EVENTS:
                    raise StoreError("event limit")
                old = replayed.get(task)
                if old is None or old[1] != rev or state not in TRANSITIONS[old[0]]:
                    raise StoreError("journal mismatch")
                replayed[task] = [state, rev+1]
                if cp and seq == cp[0]:
                    if cp[1] != expected(seq):
                        raise StoreError("checkpoint replay mismatch")
                    seen = True
            if not seen or replayed != current:
                raise StoreError("materialized state mismatch")
            return {"tasks": replayed, "unresolved": [task for task in replayed if replayed[task][0] == "running"]}
