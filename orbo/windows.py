"""Everything that talks to Windows: volume, programs, the current song and PC readings."""
import asyncio
import json
import shutil
import subprocess
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone

import comtypes
import psutil
from pycaw.pycaw import AudioUtilities

NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)
NICE = {
    "chrome.exe": "Chrome", "msedge.exe": "Edge", "firefox.exe": "Firefox", "brave.exe": "Brave",
    "wow.exe": "WoW", "vlc.exe": "VLC", "obs64.exe": "OBS", "steamwebhelper.exe": "Steam",
}


def nice(exe):
    if exe in NICE:
        return NICE[exe]
    stem = exe[:-4] if exe.endswith(".exe") else exe
    return stem[:1].upper() + stem[1:]


class Backend:
    def __init__(self):
        # Windows audio objects belong to the thread that made them, so one thread does it all.
        self.audio = ThreadPoolExecutor(1, initializer=comtypes.CoInitialize)
        self.lock = threading.Lock()
        self.order = []
        self._media = None
        self._toggle = threading.Event()
        self._pc = []
        self._programs = None
        self.smi = shutil.which("nvidia-smi")
        psutil.cpu_percent()
        for f in (self._pc_loop, self._media_loop):
            threading.Thread(target=f, daemon=True).start()

    # ---- volume ----
    @staticmethod
    def _master():
        return AudioUtilities.GetSpeakers().EndpointVolume

    @staticmethod
    def _sessions():
        out = {}
        for s in AudioUtilities.GetAllSessions():
            try:
                if s.Process:
                    out.setdefault(s.Process.name().lower(), []).append(s.SimpleAudioVolume)
            except (psutil.Error, OSError, comtypes.COMError):
                continue  # the program closed, or Windows will not say what it is
        return out

    def _read(self):
        m = self._master()
        items = [{"id": "master", "name": "Everything", "level": round(m.GetMasterVolumeLevelScalar() * 100)}]
        found = self._sessions()
        # First seen, first listed, so moons do not swap places while you turn the dial.
        self.order = [x for x in self.order if x in found] + sorted(x for x in found if x not in self.order)
        for exe in self.order:
            items.append({"id": exe, "name": nice(exe), "level": round(found[exe][0].GetMasterVolume() * 100)})
        return items, bool(m.GetMute())

    def volumes(self):
        return self.audio.submit(self._read).result(5)

    def set_volume(self, id, level):
        def go():
            if id == "master":
                self._master().SetMasterVolumeLevelScalar(level / 100, None)
                return
            for v in self._sessions()[id]:
                v.SetMasterVolume(level / 100, None)
        self.audio.submit(go).result(5)

    def set_mute(self, on):
        self.audio.submit(lambda: self._master().SetMute(int(on), None)).result(5)

    # ---- programs ----
    def programs(self):
        """Every program in the Start menu, desktop and Store alike."""
        with self.lock:
            if self._programs is None or time.time() - self._programs[0] > 60:
                r = subprocess.run(
                    ["powershell", "-NoProfile", "-NonInteractive", "-Command",
                     "[Console]::OutputEncoding=[Text.Encoding]::UTF8; ConvertTo-Json -Compress @(Get-StartApps | Select-Object Name,AppID)"],
                    capture_output=True, timeout=30, creationflags=NO_WINDOW, check=True)
                got = json.loads(r.stdout.decode("utf-8-sig") or "[]")
                if isinstance(got, dict):
                    got = got.get("value") or [got]
                apps = [{"id": a["AppID"], "name": a["Name"]} for a in got
                        if a.get("AppID") and a.get("Name") and not a["AppID"].lower().startswith(("http:", "https:"))]
                self._programs = (time.time(), sorted(apps, key=lambda a: a["name"].lower()))
            return self._programs[1]

    def launch(self, id):
        # The server has already checked that this id is one the Start menu listed.
        subprocess.Popen(["explorer.exe", "shell:AppsFolder\\" + id])

    # ---- current song ----
    def _media_loop(self):
        try:
            asyncio.run(self._watch_media())
        except Exception as e:  # the rest of Orbo works without it
            self._media = None
            print("The current song is not available:", e)

    async def _watch_media(self):
        from winrt.windows.media.control import (
            GlobalSystemMediaTransportControlsSessionManager as Manager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
        )
        mgr = await Manager.request_async()
        while True:
            try:
                s = mgr.get_current_session()
                if s and self._toggle.is_set():
                    await s.try_toggle_play_pause_async()
                    await asyncio.sleep(0.15)
                self._toggle.clear()
                if s:
                    p = await s.try_get_media_properties_async()
                    t = s.get_timeline_properties()
                    playing = s.get_playback_info().playback_status == Status.PLAYING
                    dur, pos = t.end_time.total_seconds(), t.position.total_seconds()
                    if playing and dur:  # players only report now and then, so fill in the time since
                        pos += max(0, (datetime.now(timezone.utc) - t.last_updated_time).total_seconds())
                    self._media = {"title": p.title or "Unknown", "artist": p.artist or "", "playing": playing,
                                   "pos": int(min(pos, dur)), "dur": int(dur)} if p else None
                else:
                    self._media = None
            except OSError:
                self._media = None  # the player closed while we were asking
            for _ in range(10):
                await asyncio.sleep(0.1)
                if self._toggle.is_set():
                    break

    def media(self):
        return self._media

    def play_pause(self):
        self._toggle.set()

    # ---- PC readings ----
    def _pc_loop(self):
        while True:
            time.sleep(2)
            cpu, mem = round(psutil.cpu_percent()), round(psutil.virtual_memory().percent)
            out = [{"name": "CPU", "text": f"{cpu}%", "pct": cpu}]
            if self.smi:
                try:
                    r = subprocess.run([self.smi, "--query-gpu=utilization.gpu,temperature.gpu", "--format=csv,noheader,nounits"],
                                       capture_output=True, text=True, timeout=5, creationflags=NO_WINDOW, check=True)
                    load, temp = (int(x) for x in r.stdout.splitlines()[0].split(","))
                    out += [{"name": "GPU", "text": f"{load}%", "pct": load},
                            {"name": "GPU temp", "text": f"{temp}\u00b0", "pct": temp}]
                except (OSError, subprocess.SubprocessError, ValueError, IndexError):
                    self.smi = None
            out.append({"name": "Memory", "text": f"{mem}%", "pct": mem})
            self._pc = out

    def pc(self):
        return self._pc
