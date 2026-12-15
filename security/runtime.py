"""Fail-closed local action admission. This is not an untrusted-code sandbox."""
from dataclasses import dataclass
import os
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time

ID = re.compile(r"[A-Za-z0-9_.-]{1,128}\Z")


class SecurityError(Exception):
    pass


def identifier(value):
    if not isinstance(value, str) or not ID.fullmatch(value):
        raise SecurityError("invalid identifier")
    return value


@dataclass(frozen=True)
class Action:
    argv: tuple
    capability: str
    cost_units: int
    timeout_ms: int
    isolation_required: bool = True


class Policy:
    """Registry and grants must be supplied by a trusted host, not task input."""
    def __init__(self, actions):
        if len(actions) > 256:
            raise SecurityError("action limit")
        self._actions = dict(actions)
        for key, action in self._actions.items():
            identifier(key)
            if not isinstance(action, Action):
                raise SecurityError("invalid action")
            identifier(action.capability)
            if (not isinstance(action.argv, tuple) or not 1 <= len(action.argv) <= 32
                    or any(not isinstance(a, str) or len(a) > 4096 or "\0" in a for a in action.argv)
                    or not os.path.isabs(action.argv[0])
                    or type(action.cost_units) is not int or not 1 <= action.cost_units <= 1_000_000
                    or type(action.timeout_ms) is not int or not 1 <= action.timeout_ms <= 30_000
                    or type(action.isolation_required) is not bool):
                raise SecurityError("invalid action specification")

    def _approved_action(self, action_id, capabilities, approvals):
        identifier(action_id)
        action = self._actions.get(action_id)
        if action is None or action.capability not in capabilities or action_id not in approvals:
            raise SecurityError("action denied")
        return action

    def authorize(self, action_id, capabilities, approvals):
        action = self._approved_action(action_id, capabilities, approvals)
        if action.isolation_required:
            raise SecurityError("required OS sandbox unavailable")
        return action


class Budget:
    """Atomic admission: charge full modeled units at reservation, no refund."""
    def __init__(self, units, parallelism, max_attempts=1000):
        if (type(units) is not int or not 1 <= units <= 1_000_000_000
                or type(parallelism) is not int or not 1 <= parallelism <= 16
                or type(max_attempts) is not int or not 1 <= max_attempts <= 10_000):
            raise SecurityError("invalid budget")
        self._limit = units
        self._parallelism = parallelism
        self._max_attempts = max_attempts
        self._spent = 0
        self._seen = set()
        self._active = set()
        self._lock = threading.Lock()

    def reserve(self, request_id, cost):
        identifier(request_id)
        if type(cost) is not int or cost <= 0:
            raise SecurityError("invalid cost")
        with self._lock:
            if (request_id in self._seen or len(self._seen) >= self._max_attempts
                    or len(self._active) >= self._parallelism or self._spent + cost > self._limit):
                raise SecurityError("budget denied")
            self._seen.add(request_id)
            self._active.add(request_id)
            self._spent += cost

    def finish(self, request_id):
        with self._lock:
            if request_id not in self._active:
                raise SecurityError("unknown reservation")
            self._active.remove(request_id)

    def snapshot(self):
        with self._lock:
            return {"spent": self._spent, "active": len(self._active), "attempts": len(self._seen)}


class Audit:
    """Bounded in-memory event ledger. Stores no argv, stdout or secret data."""
    def __init__(self, limit=1000):
        if type(limit) is not int or not 1 <= limit <= 10_000:
            raise SecurityError("invalid audit capacity")
        self._limit = limit
        self._events = {}
        self._lock = threading.Lock()

    def begin(self, request_id, action_id):
        identifier(request_id)
        identifier(action_id)
        with self._lock:
            if request_id in self._events or len(self._events) >= self._limit:
                raise SecurityError("audit admission denied")
            self._events[request_id] = (action_id, "admitted")

    def finish(self, request_id, status):
        with self._lock:
            action, previous = self._events[request_id]
            if previous != "admitted":
                raise SecurityError("audit already finalized")
            self._events[request_id] = (action, status)

    def snapshot(self):
        with self._lock:
            return dict(self._events)


@dataclass(frozen=True)
class Result:
    status: str
    returncode: int | None


class Executor:
    """Linux-only trusted fixed commands; no shell, arbitrary arguments or output.

    A private temporary cwd and stripped environment do not isolate filesystem
    or network. A host-trusted action must explicitly waive isolation and must
    not daemonize or escape its process group. The adapter rejects other tasks.
    """
    def __init__(self, policy, budget, audit):
        self.policy, self.budget, self.audit = policy, budget, audit

    @staticmethod
    def _kill(proc):
        # The direct child has not been reaped when poll() returns None.
        if proc.poll() is None:
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        proc.wait(timeout=5)

    def _prepare(self, action_id, capabilities, approvals):
        action = self.policy.authorize(action_id, capabilities, approvals)
        return action, action.argv

    def run(self, request_id, action_id, capabilities, approvals, cancel=None):
        self.audit.begin(request_id, action_id)
        reserved = False
        status = "denied"
        proc = None
        try:
            if sys.platform != "linux":
                raise SecurityError("Linux adapter unavailable")
            action, argv = self._prepare(action_id, capabilities, approvals)
            self.budget.reserve(request_id, action.cost_units)
            reserved = True
            status = "error"
            if cancel is not None and cancel.is_set():
                status = "cancelled"
                return Result(status, None)
            with tempfile.TemporaryDirectory(prefix="cryodag-") as cwd:
                proc = subprocess.Popen(
                    argv, shell=False, stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                    cwd=cwd, env={"PATH": "/usr/bin:/bin", "LANG": "C", "HOME": cwd},
                    start_new_session=True, close_fds=True,
                )
                deadline = time.monotonic() + action.timeout_ms / 1000
                try:
                    while True:
                        if cancel is not None and cancel.is_set():
                            self._kill(proc)
                            status = "cancelled"
                            break
                        remaining = deadline - time.monotonic()
                        if remaining <= 0:
                            self._kill(proc)
                            status = "timeout"
                            break
                        try:
                            code = proc.wait(timeout=min(0.05, remaining))
                            status = "success" if code == 0 else "failed"
                            break
                        except subprocess.TimeoutExpired:
                            continue
                finally:
                    if proc.poll() is None:
                        self._kill(proc)
                return Result(status, proc.returncode)
        finally:
            # Release parallelism only after the direct process is reaped.
            # If termination could not be confirmed, retain the reservation.
            if reserved and (proc is None or proc.poll() is not None):
                self.budget.finish(request_id)
            self.audit.finish(request_id, status)
