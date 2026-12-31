# Orbo

A tiny planet that runs your desk.

Orbo is a small Windows dashboard built around a 3D planet you design yourself. Its rings show the volume, song progress or a PC reading, and every app playing sound is a moon.

It runs in a browser window or on a spare monitor today. The Spotify Car Thing, phones and tablets come next.

## Start it

1. Install [Python](https://www.python.org/downloads/) 3.11 or newer.
2. Double-click `start.bat`. The first run takes a minute to set up.

Orbo opens at http://127.0.0.1:4747. For the screen on its own, open http://127.0.0.1:4747/screen and press F11.

## What it does

- **Volume:** turns the whole PC or any one app up and down
- **Launcher:** opens up to six programs from your Start menu
- **Now playing:** shows and pauses the current song from most players
- **PC stats:** CPU and memory, plus load and temperature for NVIDIA graphics cards
- **Planet editor:** surface, colors, clouds, rings and more, with a text code to share your planet

## Controls

| Key | Does |
| --- | --- |
| Left and right arrows | Turn the dial |
| Enter | Press the dial |
| 1 to 4 | Top buttons |
| Esc | Back to volume |

On a touch screen, tap a tile to switch to it. Tap it again to press.

## Safety

Orbo only answers the PC it runs on. It can only open programs that you added to the launcher and that Windows lists in the Start menu. Shared planet codes hold looks, never programs.

Settings are saved in `%APPDATA%\Orbo\config.json`.

## Working on it

Sample data, on any computer: `python -m orbo --demo`

Tests: `python -m unittest discover -s tests`

`orbo/windows.py` holds everything that talks to Windows. `web/index.html` is the whole screen and editor. The planet is drawn with [Three.js](https://threejs.org), which is included under the MIT license.
