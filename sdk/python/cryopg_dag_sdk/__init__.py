"""Read-only local CRYODAG v1 SDK; invokes a host-selected Rust binary."""
from pathlib import Path
import subprocess

MAX_IR = 1024 * 1024

class DagError(Exception):
    pass

class Client:
    def __init__(self, binary):
        p = Path(binary)
        if not p.is_absolute() or not p.is_file():
            raise DagError("trusted absolute binary path required")
        self.binary = str(p.resolve())

    def _call(self, command, ir):
        if not isinstance(ir, str):
            raise DagError("IR must be text")
        try:
            data = ir.encode("utf-8")
        except UnicodeError as exc:
            raise DagError("invalid UTF-8") from exc
        if len(data) > MAX_IR:
            raise DagError("IR exceeds SDK limit")
        try:
            proc = subprocess.run([self.binary, command], input=data, capture_output=True,
                                  shell=False, timeout=5, check=False)
        except (OSError, subprocess.TimeoutExpired) as exc:
            raise DagError("compiler unavailable or timed out") from exc
        if proc.returncode or len(proc.stdout) > 2 * MAX_IR:
            raise DagError("invalid graph or compiler failure")
        try:
            return proc.stdout.decode("utf-8")
        except UnicodeError as exc:
            raise DagError("invalid compiler output") from exc

    def validate(self, ir):
        return self._call("validate", ir) == "valid\n"

    def analyze(self, ir):
        canonical = self._call("canonical", ir)
        order = self._call("plan", canonical).splitlines()
        result = self._call("critical", canonical).splitlines()
        if not result or not result[0].startswith("duration ") or not result[0][9:].isdigit():
            raise DagError("invalid compiler output")
        return {"canonical": canonical, "order": order,
                "critical": {"duration": result[0][9:], "nodes": result[1:]}}
