"""Loopback-only workbench for a built UI and a local release binary."""

import argparse
import json
import os
from pathlib import Path
import subprocess
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from threading import Lock
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "ui" / "dist"
BIN = ROOT / "target" / "release" / ("solarx.exe" if os.name == "nt" else "solarx")
LOCK = Lock()
ACTIVE = {}


class Workbench(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(DIST), **kwargs)

    def allowed(self):
        if self.headers.get("Host") != f"127.0.0.1:{self.server.server_port}":
            self.send_error(403)
            return False
        return True

    def do_GET(self):
        if self.allowed():
            super().do_GET()

    def reply(self, status, data):
        self.send_response(status)
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self):
        if not self.allowed():
            return
        if (
            self.headers.get("Origin") != f"http://127.0.0.1:{self.server.server_port}"
            or self.headers.get("Content-Type") != "application/json"
        ):
            return self.send_error(403)
        if urlsplit(self.path).path != "/api":
            return self.send_error(404)
        try:
            length = int(self.headers.get("Content-Length", 0))
            if not 1 <= length <= 2_200_000:
                raise ValueError("Request too large")
            data = json.loads(self.rfile.read(length))
            job = data["job"]
            op = data["operation"]
            if not isinstance(job, str) or len(job) > 80:
                raise ValueError("Invalid job")
            with LOCK:
                if op == "cancel":
                    if job in ACTIVE:
                        ACTIVE[job].kill()
                    return self.reply(200, b"null")
                if len(ACTIVE) >= 4 or job in ACTIVE:
                    raise ValueError("Solver busy")
                if op not in ("check", "run", "eqe"):
                    raise ValueError("Unsupported operation")
                index = int(data["index"])
                source = data["input"].encode("utf8")
                if len(source) > 1048576:
                    raise ValueError("Device exceeds 1 MiB")
                cmd = [BIN, op, "-"] + ([str(index)] if op == "run" else [])
                child = subprocess.Popen(
                    cmd,
                    stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                )
                ACTIVE[job] = child
            try:
                out, err = child.communicate(source, timeout=180)
            except subprocess.TimeoutExpired:
                child.kill()
                child.communicate()
                raise ValueError("Time limit exceeded") from None
            finally:
                with LOCK:
                    ACTIVE.pop(job, None)
            if child.returncode:
                raise ValueError(
                    err.decode("utf8", errors="replace").strip() or "Cancelled"
                )
            self.reply(200, out)
        except (
            ValueError,
            TypeError,
            AttributeError,
            KeyError,
            OverflowError,
            RecursionError,
        ) as exc:
            self.reply(400, json.dumps(str(exc)).encode())


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--port", type=int, default=4317)
    if not BIN.is_file() or not (DIST / "index.html").is_file():
        cli.error("Build the Rust release binary and ui/dist first.")
    server = ThreadingHTTPServer(("127.0.0.1", cli.parse_args().port), Workbench)
    print(f"SolarX-1D · http://127.0.0.1:{server.server_port}", flush=True)
    server.serve_forever()
