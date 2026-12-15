"""Opt-in Bubblewrap backend for a host-provisioned minimal runtime tree.

No automatic provisioning, privilege elevation or fallback. This adapter does
not certify arbitrary untrusted programs, cgroup limits or host configuration.
"""
import os
from pathlib import Path, PurePosixPath
import sys

from .runtime import Executor, SecurityError


class NativeExecutor(Executor):
    """Fixed host actions inside a dedicated read-only root and namespaces.

    The host must trust the launcher and own an immutable, minimal runtime tree
    without secrets, device nodes or nested host mounts. Tasks supply only IDs.
    A failed launcher is a failed action, never an unsandboxed retry.
    """
    def __init__(self, policy, budget, audit, *, launcher, runtime_root):
        super().__init__(policy, budget, audit)
        if sys.platform != "linux":
            raise SecurityError("native Linux backend unavailable")
        self.launcher = self._absolute(launcher, "launcher")
        self.root = self._absolute(runtime_root, "runtime root")
        if not self.launcher.is_file() or not os.access(self.launcher, os.X_OK):
            raise SecurityError("native launcher unavailable")
        if self.root == Path("/") or not self.root.is_dir():
            raise SecurityError("dedicated runtime root required")
        for mount in ("proc", "dev", "tmp", "work"):
            target = self.root / mount
            if target.is_symlink() or not target.is_dir():
                raise SecurityError("invalid runtime mountpoint")

    @staticmethod
    def _absolute(value, label):
        try:
            path = Path(value)
            if not path.is_absolute():
                raise SecurityError(f"absolute {label} required")
            return path.resolve(strict=True)
        except (OSError, RuntimeError, TypeError, ValueError) as error:
            raise SecurityError(f"invalid {label}") from error

    def _prepare(self, action_id, capabilities, approvals):
        action = self.policy._approved_action(action_id, capabilities, approvals)
        executable = PurePosixPath(action.argv[0])
        if (not executable.is_absolute() or str(executable) != action.argv[0]
                or executable.anchor != "/" or ".." in executable.parts
                or len(executable.parts) < 2):
            raise SecurityError("invalid runtime executable")
        try:
            target = (self.root / str(executable).lstrip("/")).resolve(strict=True)
            target.relative_to(self.root)
        except (OSError, RuntimeError, ValueError) as error:
            raise SecurityError("executable outside runtime root or missing") from error
        if not target.is_file() or not os.access(target, os.X_OK):
            raise SecurityError("runtime executable unavailable")
        argv = (
            str(self.launcher),
            "--unshare-user", "--unshare-pid", "--unshare-net",
            "--unshare-ipc", "--unshare-uts", "--disable-userns",
            "--die-with-parent", "--new-session", "--cap-drop", "ALL",
            "--clearenv", "--setenv", "PATH", "/bin:/usr/bin",
            "--setenv", "HOME", "/work", "--setenv", "LANG", "C",
            "--ro-bind", str(self.root), "/",
            "--proc", "/proc", "--dev", "/dev",
            "--tmpfs", "/tmp", "--tmpfs", "/work",
            "--chdir", "/work", "--", *action.argv,
        )
        return action, argv
