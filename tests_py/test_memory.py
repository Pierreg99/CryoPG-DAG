import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest

from memory.store import Store, StoreError, V1


class MemoryTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = Path(self.tmp.name) / "state.sqlite"

    def tearDown(self):
        self.tmp.cleanup()

    def test_persistence_and_replay(self):
        with Store(self.path) as s:
            s.create_run("r", ["b", "a"])
            self.assertEqual(s.transition("r", "a", "e1", 0, "running"), 1)
            s.checkpoint("r")
            s.transition("r", "a", "e2", 1, "succeeded")
        with Store(self.path) as s:
            self.assertEqual(s.recover("r"), {"tasks": {"a": ["succeeded", 2], "b": ["pending", 0]}, "unresolved": []})

    def test_idempotent_event_and_conflict(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
            s.transition("r", "a", "e1", 0, "running")
            s.transition("r", "a", "e2", 1, "succeeded")
            self.assertEqual(s.transition("r", "a", "e1", 0, "running"), 1)
            with self.assertRaises(StoreError):
                s.transition("r", "a", "e1", 1, "failed")
            self.assertEqual(s.snapshot("r")["a"], ["succeeded", 2])

    def test_stale_revision_across_connections(self):
        with Store(self.path) as s, Store(self.path) as other:
            s.create_run("r", ["a"])
            s.transition("r", "a", "e1", 0, "running")
            with self.assertRaises(StoreError):
                other.transition("r", "a", "e2", 0, "cancelled")
            self.assertEqual(other.recover("r")["unresolved"], ["a"])

    def test_invalid_transition_does_not_append(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
            with self.assertRaises(StoreError):
                s.transition("r", "a", "bad", 0, "succeeded")
            self.assertEqual(s.recover("r")["tasks"]["a"], ["pending", 0])
            self.assertEqual(s.db.execute("SELECT COUNT(*) FROM events").fetchone()[0], 0)

    def test_checkpoint_tamper_detected(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
            s.checkpoint("r")
            s.db.execute("UPDATE checkpoints SET payload='tampered'")
            with self.assertRaises(StoreError):
                s.recover("r")

    def test_materialized_tamper_detected(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
            s.db.execute("UPDATE tasks SET state='succeeded',revision=1")
            with self.assertRaises(StoreError):
                s.recover("r")

    def test_zero_event_checkpoint(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
            self.assertEqual(len(s.checkpoint("r")), 64)
            self.assertEqual(s.recover("r")["tasks"]["a"], ["pending", 0])

    def test_real_process_crash_rolls_back(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
        code = ("import os,sqlite3,sys; c=sqlite3.connect(sys.argv[1]); "
                "c.execute('BEGIN IMMEDIATE'); "
                "c.execute(\"UPDATE tasks SET state='running',revision=1\"); os._exit(23)")
        child = subprocess.run([sys.executable, "-c", code, str(self.path)], timeout=5)
        self.assertEqual(child.returncode, 23)
        with Store(self.path) as s:
            self.assertEqual(s.recover("r")["tasks"]["a"], ["pending", 0])

    def test_committed_state_survives_abrupt_exit(self):
        with Store(self.path) as s:
            s.create_run("r", ["a"])
        code = ("import os,sys; from memory.store import Store; "
                "s=Store(sys.argv[1]); s.transition('r','a','e1',0,'running'); os._exit(24)")
        child = subprocess.run([sys.executable, "-c", code, str(self.path)], timeout=5)
        self.assertEqual(child.returncode, 24)
        with Store(self.path) as s:
            self.assertEqual(s.recover("r")["unresolved"], ["a"])

    def test_v1_migration_preserves_data(self):
        with sqlite3.connect(self.path) as db:
            for stmt in V1:
                db.execute(stmt)
            db.execute("INSERT INTO runs VALUES('r')")
            db.execute("INSERT INTO tasks VALUES('r','a','pending',0)")
            db.execute("PRAGMA user_version=1")
        with Store(self.path) as s:
            self.assertEqual(s.db.execute("PRAGMA user_version").fetchone()[0], 2)
            s.checkpoint("r")
            self.assertEqual(s.recover("r")["tasks"]["a"], ["pending", 0])

    def test_unknown_schema_fails_closed(self):
        with sqlite3.connect(self.path) as db:
            db.execute("PRAGMA user_version=99")
        with self.assertRaises(StoreError):
            Store(self.path)

    def test_input_and_run_validation(self):
        with Store(self.path) as s:
            with self.assertRaises(StoreError):
                s.create_run("bad id", ["a"])
            with self.assertRaises(StoreError):
                s.create_run("r", ["a", "a"])
            s.create_run("r", ["a"])
            with self.assertRaises(StoreError):
                s.create_run("r", ["b"])
            with self.assertRaises(StoreError):
                s.transition("r", "a", "e", True, "running")


if __name__ == "__main__":
    unittest.main()
