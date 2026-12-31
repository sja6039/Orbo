import http.client
import json
import tempfile
import threading
import unittest
from pathlib import Path

from orbo.config import Config, clean
from orbo.demo import Backend
from orbo.server import Hub, make_server


class Web(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.b = Backend()
        self.path = Path(self.dir.name) / "c.json"
        self.s = make_server(Hub(self.b, True, Config(self.path)), 0)
        self.port = self.s.server_address[1]
        threading.Thread(target=self.s.serve_forever, daemon=True).start()

    def tearDown(self):
        self.s.shutdown()
        self.s.server_close()
        self.dir.cleanup()

    def ask(self, method, path, body=None, **head):
        c = http.client.HTTPConnection("127.0.0.1", self.port, timeout=5)
        head = {k.replace("_", "-"): v for k, v in head.items()}
        c.request(method, path, None if body is None else json.dumps(body), head)
        r = c.getresponse()
        data = r.read()
        c.close()
        return r.status, json.loads(data) if "json" in r.getheader("Content-Type") else data

    def post(self, path, body):
        return self.ask("POST", path, body, X_Orbo="1")

    def test_volume(self):
        self.assertEqual(self.post("/api/volume", {"id": "spotify.exe", "level": 12})[0], 200)
        self.assertEqual(self.b.levels["spotify.exe"], 12)
        for bad in (101, -1, "9", True, None):
            self.assertEqual(self.post("/api/volume", {"id": "spotify.exe", "level": bad})[0], 400)
        self.assertEqual(self.b.levels["spotify.exe"], 12)

    def test_other_sites_are_refused(self):
        self.assertEqual(self.ask("POST", "/api/mute", {"on": True})[0], 403)
        self.assertEqual(self.ask("GET", "/api/state", Host="evil.example")[0], 403)
        self.assertFalse(self.b.muted)

    def test_only_pinned_programs_open(self):
        self.assertEqual(self.post("/api/launch", {"id": "demo.steam"})[0], 400)
        self.post("/api/config", {"apps": [{"id": "demo.steam", "name": "Steam"}, {"id": "C:\\bad.exe", "name": "x"}]})
        self.assertEqual(self.post("/api/launch", {"id": "C:\\bad.exe"})[0], 400)
        self.assertEqual(self.post("/api/launch", {"id": "demo.steam"})[0], 200)
        self.assertEqual(self.b.launched, ["demo.steam"])

    def test_settings_survive_restart_and_partial_saves(self):
        self.post("/api/config", {"look": {"planet": {"type": "gas", "seed": 7}}})
        self.post("/api/config", {"names": {"game.exe": "WoW"}, "hidden": ["discord.exe"]})
        c = Config(self.path).data
        self.assertEqual(c["look"]["planet"]["seed"], 7)
        v = [x["name"] for x in self.ask("GET", "/api/state")[1]["volumes"]]
        self.assertIn("WoW", v)
        self.assertNotIn("Discord", v)

    def test_broken_file_is_kept(self):
        self.path.write_text("{oops")
        c = Config(self.path)
        self.assertTrue(c.problem)
        self.assertEqual(self.path.with_suffix(".broken.json").read_text(), "{oops")

    def test_junk(self):
        for j in (None, [], {"apps": 3, "names": [], "look": {"planet": 1, "buttons": [1, 2, 3, 4]}}):
            clean(j)
        self.assertEqual(self.ask("GET", "/../orbo/config.py")[0], 404)


if __name__ == "__main__":
    unittest.main()
