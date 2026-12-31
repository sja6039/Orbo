"""Sample data, so the screen can be tried or worked on without Windows."""
import math
import time


class Backend:
    def __init__(self):
        self.levels = {"master": 64, "game.exe": 70, "spotify.exe": 45, "chrome.exe": 30, "discord.exe": 55}
        self.muted = False
        self.playing = True
        self.pos, self.at = 74.0, time.time()
        self.launched = []

    def volumes(self):
        n = {"master": "Everything", "game.exe": "Game", "spotify.exe": "Spotify", "chrome.exe": "Chrome", "discord.exe": "Discord"}
        return [{"id": k, "name": n[k], "level": v} for k, v in self.levels.items()], self.muted

    def set_volume(self, id, level):
        if id not in self.levels:
            raise KeyError(id)
        self.levels[id] = level

    def set_mute(self, on):
        self.muted = on

    def programs(self):
        return [{"id": "demo." + n.lower(), "name": n} for n in ("Browser", "Calculator", "Notepad", "Spotify", "Steam", "VS Code")]

    def launch(self, id):
        self.launched.append(id)

    def media(self):
        now = time.time()
        if self.playing:
            self.pos = (self.pos + now - self.at) % 212
        self.at = now
        return {"title": "Night Bus Home", "artist": "The Soft Errors", "playing": self.playing, "pos": int(self.pos), "dur": 212}

    def play_pause(self):
        self.media()
        self.playing = not self.playing

    def pc(self):
        w = lambda a, b, s: round(a + b * math.sin(time.time() / s))
        cpu, gpu, temp, mem = w(34, 18, 5), w(60, 25, 7), w(66, 6, 11), w(47, 3, 20)
        return [
            {"name": "CPU", "text": f"{cpu}%", "pct": cpu},
            {"name": "GPU", "text": f"{gpu}%", "pct": gpu},
            {"name": "GPU temp", "text": f"{temp}\u00b0", "pct": temp},
            {"name": "Memory", "text": f"{mem}%", "pct": mem},
        ]
