"""Run the actual local Studio UI in an installed Chromium/Chrome. No download."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import shutil
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]
browser = next((p for name in ("google-chrome", "chromium", "chromium-browser") if (p := shutil.which(name))), None)
if browser is None:
    raise SystemExit("BROWSER_BLOCKED: Chrome/Chromium not installed")
handler = partial(SimpleHTTPRequestHandler, directory=str(ROOT / "studio"))
with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
    worker = threading.Thread(target=server.serve_forever, daemon=True)
    worker.start()
    try:
        with tempfile.TemporaryDirectory() as profile:
            result = subprocess.run(
                [browser, "--headless=new", "--disable-gpu", "--disable-background-networking",
                 "--no-first-run", "--no-default-browser-check", "--disable-dev-shm-usage",
                 "--user-data-dir=" + profile, "--virtual-time-budget=5000", "--dump-dom",
                 f"http://127.0.0.1:{server.server_port}/e2e.html"],
                capture_output=True, text=True, timeout=30)
        if result.returncode or 'id="result">STUDIO_BROWSER_PASS</p>' not in result.stdout:
            print(result.stdout[-4000:])
            print(result.stderr[-4000:])
            raise SystemExit("STUDIO_BROWSER_FAIL")
        print("STUDIO_BROWSER_PASS")
    finally:
        server.shutdown()
        worker.join(timeout=3)
