import argparse
import json
import os
import sys
import urllib.request
import webbrowser

from .server import Hub, make_server

PORT = 4747


def already_running(port):
    """True when the program holding the port is another Orbo."""
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/api/hello", timeout=2) as r:
            return json.load(r).get("app") == "orbo"
    except Exception:
        return False


def main():
    p = argparse.ArgumentParser(prog="orbo", description="A tiny planet that runs your desk.")
    p.add_argument("--demo", action="store_true", help="use sample data and change nothing on this PC")
    p.add_argument("--port", type=int, default=PORT)
    p.add_argument("--no-browser", action="store_true")
    a = p.parse_args()
    url = f"http://127.0.0.1:{a.port}/"

    if a.demo:
        from .demo import Backend
    elif os.name == "nt":
        from .windows import Backend
    else:
        sys.exit("Orbo controls Windows. On this computer, try: python -m orbo --demo")

    try:
        server = make_server(None, a.port)
    except OSError:
        if already_running(a.port):
            print("Orbo is already running. Opening it.")
            webbrowser.open(url)
            return
        sys.exit(f"Another program is using port {a.port}. Try: python -m orbo --port {a.port + 1}")

    server.hub = Hub(Backend(), demo=a.demo)
    print(f"Orbo is running at {url}")
    print(f"Screen only, for a spare monitor: {url}screen")
    print("Close this window or press Ctrl+C to stop.")
    if not a.no_browser:
        webbrowser.open(url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
