import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

from security.runtime import Action, Audit, Budget, Executor, Policy, SecurityError


def action(code="pass", timeout=2000, isolate=False, cost=2):
    return Action((sys.executable, "-c", code), "local", cost, timeout, isolate)


class PolicyTests(unittest.TestCase):
    def test_default_isolation_fails_closed(self):
        p = Policy({"a": Action((sys.executable,), "local", 1, 100)})
        with self.assertRaisesRegex(SecurityError, "sandbox"):
            p.authorize("a", {"local"}, {"a"})

    def test_no_unknown_action_or_missing_grants(self):
        p = Policy({"a": action()})
        for aid, caps, grants in [("b", {"local"}, {"b"}), ("a", set(), {"a"}), ("a", {"local"}, set())]:
            with self.assertRaises(SecurityError):
                p.authorize(aid, caps, grants)

    def test_bad_executable_and_limits(self):
        for a in [Action(("python",), "local", 1, 1, False), action(timeout=0), action(cost=0)]:
            with self.assertRaises(SecurityError):
                Policy({"a": a})

    def test_budget_limit_and_duplicate(self):
        b = Budget(4, 1)
        b.reserve("one", 2)
        with self.assertRaises(SecurityError):
            b.reserve("two", 2)
        b.finish("one")
        with self.assertRaises(SecurityError):
            b.reserve("one", 2)
        b.reserve("two", 2)
        b.finish("two")
        with self.assertRaises(SecurityError):
            b.reserve("three", 1)
        self.assertEqual(b.snapshot(), {"spent": 4, "active": 0, "attempts": 2})

    def test_atomic_concurrent_budget(self):
        b = Budget(100, 1)
        barrier = threading.Barrier(2)
        admitted = []
        denied = []
        def reserve(i):
            barrier.wait(timeout=2)
            try:
                b.reserve(i, 1)
                admitted.append(i)
            except SecurityError:
                denied.append(i)
        threads = [threading.Thread(target=reserve,args=(i,)) for i in ("a","b")]
        for t in threads:
            t.start()
        for t in threads:
            t.join(timeout=3)
        self.assertEqual((len(admitted),len(denied)),(1,1))
        b.finish(admitted[0])

    def test_attempt_and_audit_capacity(self):
        b = Budget(10, 2, max_attempts=1)
        b.reserve("one", 1)
        b.finish("one")
        with self.assertRaises(SecurityError):
            b.reserve("two", 1)
        a = Audit(1)
        a.begin("one","x")
        a.finish("one","success")
        with self.assertRaises(SecurityError):
            a.begin("two","x")
        self.assertEqual(a.snapshot(), {"one": ("x","success")})


@unittest.skipUnless(sys.platform == "linux", "Linux process adapter")
class ExecutionTests(unittest.TestCase):
    def executor(self, a, units=10):
        return Executor(Policy({"job": a}), Budget(units, 1), Audit())

    def test_actual_process_success_and_failure(self):
        for code, expected in [("pass", "success"), ("raise SystemExit(7)", "failed")]:
            e = self.executor(action(code))
            result = e.run("req","job",{"local"},{"job"})
            self.assertEqual(result.status,expected)
            self.assertEqual(result.returncode,0 if expected=="success" else 7)
            self.assertEqual(e.budget.snapshot()["active"],0)
            self.assertEqual(e.audit.snapshot()["req"],("job",expected))

    def test_timeout_terminates_direct_child(self):
        e = self.executor(action("import time;time.sleep(10)",timeout=100))
        result = e.run("req","job",{"local"},{"job"})
        self.assertEqual(result.status,"timeout")
        self.assertLess(result.returncode,0)
        self.assertEqual(e.budget.snapshot()["active"],0)

    def test_cancel_before_start_and_during_execution(self):
        for before in (True,False):
            e = self.executor(action("import time;time.sleep(10)",timeout=2000))
            cancel = threading.Event()
            timer = None
            if before:
                cancel.set()
            else:
                timer = threading.Timer(0.1,cancel.set)
                timer.start()
            try:
                result = e.run("req","job",{"local"},{"job"},cancel)
                self.assertEqual(result.status,"cancelled")
                if before:
                    self.assertIsNone(result.returncode)
                else:
                    self.assertLess(result.returncode,0)
            finally:
                if timer:
                    timer.cancel()
                    timer.join()

    def test_process_group_timeout(self):
        with tempfile.TemporaryDirectory() as d:
            marker = Path(d)/"escaped"
            code = ("import os,time,pathlib; p=os.fork(); "
                    "time.sleep(0.6 if p==0 else 10); "
                    f"pathlib.Path({str(marker)!r}).touch()")
            e = self.executor(action(code,timeout=150))
            self.assertEqual(e.run("req","job",{"local"},{"job"}).status,"timeout")
            time.sleep(0.7)
            self.assertFalse(marker.exists())

    def test_denial_does_not_execute_or_charge(self):
        with tempfile.TemporaryDirectory() as d:
            marker = Path(d)/"side-effect"
            e = self.executor(action(f"open({str(marker)!r},'w').close()",isolate=True))
            with self.assertRaises(SecurityError):
                e.run("req","job",{"local"},{"job"})
            self.assertFalse(marker.exists())
            self.assertEqual(e.budget.snapshot()["spent"],0)
            self.assertEqual(e.audit.snapshot()["req"],("job","denied"))

    def test_stripped_environment(self):
        # A fixed executable checks that an inherited variable is absent.
        import os
        from unittest.mock import patch
        e = self.executor(action("import os; assert 'CRYODAG_TEST_SECRET' not in os.environ"))
        with patch.dict(os.environ, {"CRYODAG_TEST_SECRET":"test-only"}):
            self.assertEqual(e.run("req","job",{"local"},{"job"}).status,"success")


if __name__ == "__main__":
    unittest.main()
