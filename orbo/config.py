"""Saved settings. The planet is looks only. Programs are stored by id, never as a command."""
import json
import os
import re
import tempfile
import threading
from pathlib import Path

HEX = re.compile(r"#[0-9a-fA-F]{6}\Z")
ACTIONS = {"volume", "launch", "music", "pc", "mute"}
DEFAULT = {"look": {}, "apps": [], "names": {}, "hidden": []}


def folder():
    if os.name == "nt":
        return Path(os.environ.get("APPDATA", Path.home())) / "Orbo"
    return Path.home() / ".config" / "orbo"


def text(v, n=40):
    return v.strip()[:n] if isinstance(v, str) else ""


def clean_look(o):
    """Keep only known kinds of value. The page checks the ranges."""
    if not isinstance(o, dict):
        return {}
    out = {}
    planet = o.get("planet")
    if isinstance(planet, dict):
        out["planet"] = {
            str(k)[:12]: v
            for k, v in list(planet.items())[:40]
            if (isinstance(v, (int, float)) and not isinstance(v, bool) and abs(v) < 10000)
            or v in ("rock", "gas")
            or (isinstance(v, str) and HEX.match(v))
        }
    if o.get("layout") in ("dash", "simple"):
        out["layout"] = o["layout"]
    if o.get("clock") in ("12", "24"):
        out["clock"] = o["clock"]
    if text(o.get("font")):
        out["font"] = text(o["font"])
    b = o.get("buttons")
    if isinstance(b, list) and len(b) == 4 and all(isinstance(x, str) and x in ACTIONS for x in b):
        out["buttons"] = b
    return out


def clean(o):
    o = o if isinstance(o, dict) else {}
    apps, seen = [], set()
    for a in o.get("apps") if isinstance(o.get("apps"), list) else []:
        if isinstance(a, dict) and isinstance(a.get("id"), str) and a["id"] and a["id"] not in seen:
            seen.add(a["id"])
            apps.append({"id": a["id"][:500], "name": text(a.get("name")) or "Program"})
    names = o.get("names") if isinstance(o.get("names"), dict) else {}
    hidden = o.get("hidden") if isinstance(o.get("hidden"), list) else []
    return {
        "look": clean_look(o.get("look")),
        "apps": apps[:6],
        "names": {str(k)[:120]: text(v, 20) for k, v in list(names.items())[:200] if text(v)},
        "hidden": [h[:120] for h in hidden if isinstance(h, str)][:200],
    }


class Config:
    def __init__(self, path=None):
        self.path = Path(path) if path else folder() / "config.json"
        self.lock = threading.Lock()
        self.rev = 1
        self.problem = ""
        self.data = clean({})
        try:
            self.data = clean(json.loads(self.path.read_text("utf-8")))
        except FileNotFoundError:
            pass
        except (OSError, ValueError) as e:
            self.problem = f"Could not read {self.path}: {e}"
            try:  # keep the damaged file so nothing is lost when we save
                self.path.replace(self.path.with_suffix(".broken.json"))
            except OSError:
                pass

    def update(self, changes):
        with self.lock:
            new = clean({**self.data, **{k: v for k, v in changes.items() if k in DEFAULT}})
            self.path.parent.mkdir(parents=True, exist_ok=True)
            fd, tmp = tempfile.mkstemp(dir=self.path.parent, suffix=".tmp")
            with os.fdopen(fd, "w", encoding="utf-8") as f:
                json.dump(new, f, indent=1)
            os.replace(tmp, self.path)
            self.data = new
            self.rev += 1
            return self.rev
