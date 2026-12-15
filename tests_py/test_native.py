import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from security.native import NativeExecutor
from security.runtime import Action, Audit, Budget, Policy, SecurityError


def root_tree(root):
    for directory in ("bin", "proc", "dev", "tmp", "work"):
        (root / directory).mkdir()


def executor(root, launcher, argv=("/bin/probe",)):
    return NativeExecutor(Policy({"job": Action(argv, "local", 1, 2000)}),
                          Budget(10, 1), Audit(), launcher=launcher,
                          runtime_root=root)


@unittest.skipUnless(sys.platform == "linux", "Linux namespace backend")
class NativeContractTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name) / "root"
        self.root.mkdir()
        root_tree(self.root)
        self.probe = self.root / "bin/probe"
        self.probe.write_text("fixture, never executed by contract tests")
        self.probe.chmod(0o500)

    def test_missing_launcher_fails_closed(self):
        with self.assertRaises(SecurityError):
            executor(self.root, self.root / "missing")

    def test_host_root_rejected(self):
        with self.assertRaises(SecurityError):
            executor(Path("/"), sys.executable)

    def test_symlink_mountpoint_rejected(self):
        (self.root / "work").rmdir()
        (self.root / "work").symlink_to("/tmp")
        with self.assertRaises(SecurityError):
            executor(self.root, sys.executable)

    def test_plan_is_explicit_and_never_uses_host_executable(self):
        e = executor(self.root, sys.executable)
        _, argv = e._prepare("job", {"local"}, {"job"})
        for option in ("--unshare-user", "--unshare-pid", "--unshare-net",
                       "--disable-userns", "--die-with-parent", "--clearenv"):
            self.assertIn(option, argv)
        self.assertNotIn("--share-net", argv)
        self.assertEqual(argv.count("--ro-bind"), 1)
        self.assertEqual(argv[argv.index("--ro-bind")+1:argv.index("--ro-bind")+3],
                         (str(self.root.resolve()), "/"))
        self.assertEqual(argv[-2:], ("--", "/bin/probe"))

    def test_missing_approval_and_escaping_executable_do_not_start(self):
        e = executor(self.root, sys.executable)
        with patch("security.runtime.subprocess.Popen") as popen:
            with self.assertRaises(SecurityError):
                e.run("req", "job", {"local"}, set())
            popen.assert_not_called()
        self.assertEqual(e.budget.snapshot()["spent"], 0)
        self.probe.unlink()
        self.probe.symlink_to(sys.executable)
        with self.assertRaises(SecurityError):
            e._prepare("job", {"local"}, {"job"})

    def test_failed_launcher_never_falls_back(self):
        # Mock only the launcher start failure, not native isolation evidence.
        e = executor(self.root, sys.executable)
        with patch("security.runtime.subprocess.Popen", side_effect=OSError("launcher failed")) as popen:
            with self.assertRaises(OSError):
                e.run("req", "job", {"local"}, {"job"})
            self.assertEqual(popen.call_count, 1)
        self.assertEqual(e.budget.snapshot()["active"], 0)
        self.assertEqual(e.audit.snapshot()["req"], ("job", "error"))


@unittest.skipUnless(sys.platform == "linux", "Linux namespace backend")
class NativeEvidenceTests(unittest.TestCase):
    def unavailable(self, reason):
        if os.environ.get("CRYODAG_REQUIRE_NATIVE") == "1":
            self.fail(reason)
        self.skipTest("NATIVE_ISOLATION_NOT_RUN: " + reason)

    def test_real_filesystem_and_network_namespaces(self):
        bwrap, cc = shutil.which("bwrap"), shutil.which("cc")
        if not bwrap or not cc:
            self.unavailable("Bubblewrap or C compiler unavailable")
        with tempfile.TemporaryDirectory() as d:
            base = Path(d)
            root = base / "root"
            root.mkdir()
            root_tree(root)
            source = Path(__file__).parent / "fixtures/isolation_probe.c"
            try:
                subprocess.run([cc, "-static", str(source), "-o", str(root / "bin/probe")],
                               check=True, timeout=15, capture_output=True)
            except (OSError, subprocess.SubprocessError):
                self.unavailable("static fixture build unavailable")
            preflight = executor(root, bwrap, ("/bin/probe", "ready"))
            if preflight.run("preflight", "job", {"local"}, {"job"}).status != "success":
                self.unavailable("namespace launcher preflight failed")
            marker = base / "host-marker"
            marker.write_text("test-only")
            with socket.socket() as listener:
                listener.bind(("127.0.0.1", 0))
                listener.listen(1)
                args = ("/bin/probe", str(marker), os.readlink("/proc/self/ns/net"),
                        str(listener.getsockname()[1]))
                e = executor(root, bwrap, args)
                with patch.dict(os.environ, {"CRYODAG_TEST_SECRET": "test-only"}):
                    result = e.run("probe", "job", {"local"}, {"job"})
                self.assertEqual(result.status, "success", result)
                self.assertEqual(marker.read_text(), "test-only")
                self.assertFalse((root / "bin/new-file").exists())
                self.assertFalse((root / "work/ok").exists())
                self.assertEqual(e.budget.snapshot()["active"], 0)
                print("NATIVE_ISOLATION_PASS: dedicated root, tmpfs, network namespace")


if __name__ == "__main__":
    unittest.main()
