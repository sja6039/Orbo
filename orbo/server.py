"""The local web server. It answers this PC only, and only pages that Orbo itself served."""
import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from .config import Config

WEB = Path(__file__).resolve().parent.parent / "web"
FILES = {
    "/": ("index.html", "text/html; charset=utf-8"),
    "/screen": ("index.html", "text/html; charset=utf-8"),
    "/three.min.js": ("three.min.js", "text/javascript; charset=utf-8"),
}
LIMIT = 100_000


class Hub:
    """Joins the PC side (real or demo) to the saved settings."""

    def __init__(self, backend, demo=False, config=None):
        self.b, self.demo, self.config = backend, demo, config or Config()

    def state(self):
        c, errors = self.config.data, []
        try:
            items, muted = self.b.volumes()
        except Exception as e:
            items, muted = [], False
            errors.append(f"Volume is not available: {e or type(e).__name__}")
        if self.config.problem:
            errors.append(self.config.problem)
        shown = [{**i, "name": c["names"].get(i["id"], i["name"])} for i in items if i["id"] not in c["hidden"]]
        return {"rev": self.config.rev, "demo": self.demo, "volumes": (shown or items)[:6], "muted": muted,
                "media": self.b.media(), "pc": self.b.pc(), "errors": errors}

    def volume(self, d):
        level = d["level"]
        if isinstance(level, bool) or not isinstance(level, (int, float)) or not 0 <= level <= 100:
            raise ValueError("level must be 0 to 100")
        self.b.set_volume(str(d["id"]), round(level))

    def mute(self, d):
        self.b.set_mute(d["on"] is True)

    def play(self, d):
        self.b.play_pause()

    def launch(self, d):
        id = d["id"]
        if id not in {a["id"] for a in self.config.data["apps"]}:
            raise ValueError("that program is not in your launcher")
        if id not in {p["id"] for p in self.b.programs()}:
            raise ValueError("Windows no longer lists that program")
        self.b.launch(id)

    def save(self, d):
        return {"rev": self.config.update(d)}


class Handler(BaseHTTPRequestHandler):
    server_version = "Orbo"
    timeout = 20

    def log_message(self, *a):
        pass

    def send(self, code, body, kind="application/json"):
        body = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("X-Frame-Options", "DENY")
        self.end_headers()
        self.wfile.write(body)

    def allowed(self):
        # Stops a web page elsewhere from reaching Orbo through a name that points at this PC.
        port = self.server.server_address[1]
        if self.headers.get("Host", "") in (f"127.0.0.1:{port}", f"localhost:{port}"):
            return True
        self.send(403, {"error": "Orbo only answers this PC."})
        return False

    def do_GET(self):
        if not self.allowed():
            return
        path, hub = self.path.split("?")[0], self.server.hub
        try:
            if path in FILES:
                name, kind = FILES[path]
                self.send(200, (WEB / name).read_bytes(), kind)
            elif path == "/api/hello":
                self.send(200, {"app": "orbo"})
            elif path == "/api/state":
                self.send(200, hub.state())
            elif path == "/api/config":
                self.send(200, {**hub.config.data, "rev": hub.config.rev})
            elif path == "/api/programs":
                self.send(200, hub.b.programs())
            else:
                self.send(404, {"error": "Not found."})
        except (ConnectionError, TimeoutError):
            pass
        except Exception as e:
            self.send(500, {"error": str(e) or type(e).__name__})

    def do_POST(self):
        if not self.allowed():
            return
        # Other sites cannot send this header, so they cannot open programs or change volume.
        if self.headers.get("X-Orbo") != "1":
            self.send(403, {"error": "Missing Orbo header."})
            return
        hub = self.server.hub
        do = {"/api/volume": hub.volume, "/api/mute": hub.mute, "/api/play": hub.play,
              "/api/launch": hub.launch, "/api/config": hub.save}.get(self.path)
        if not do:
            self.send(404, {"error": "Not found."})
            return
        try:
            n = int(self.headers.get("Content-Length", 0))
            if not 0 <= n <= LIMIT:
                self.close_connection = True
                self.send(413, {"error": "Too much data."})
                return
            d = json.loads(self.rfile.read(n) or b"{}")
            if not isinstance(d, dict):
                raise ValueError("expected an object")
            self.send(200, do(d) or {"ok": True})
        except (ConnectionError, TimeoutError):
            pass
        except (KeyError, ValueError, TypeError) as e:
            self.send(400, {"error": str(e)})
        except Exception as e:
            self.send(500, {"error": str(e) or type(e).__name__})


class Server(ThreadingHTTPServer):
    daemon_threads = True
    # On Windows, address reuse would let two copies share one port without an error.
    allow_reuse_address = os.name != "nt"


def make_server(hub, port):
    s = Server(("127.0.0.1", port), Handler)
    s.hub = hub
    return s
