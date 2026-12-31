# Orbo

A tiny planet for your Spotify Car Thing that runs your Windows PC.

Orbo turns the Car Thing into a desk controller built around a 3D planet you design yourself. Its rings show the volume, song progress or a PC reading, and every app playing sound is a moon.

## Status

Orbo is at version 0.1.0. The Windows app, the planet editor and the 800 x 480 Car Thing screen work today, in a browser on your PC. The editor page shows a Car Thing with a working dial, back button and four top buttons.

**Orbo does not load onto a real Car Thing yet.** This repo has no installer or USB connection for the device, and nothing here has been confirmed on the hardware.

## Start it

You need Windows and [Python](https://www.python.org/downloads/) 3.11 or newer.

1. Download this repo.
2. Double-click `start.bat`. The first run takes a minute to set up.

The editor and Car Thing preview open at http://127.0.0.1:4747. The device screen on its own is at http://127.0.0.1:4747/screen.

## What it does

- **Volume:** turns the whole PC or any one app up and down
- **Launcher:** opens up to six programs from your Start menu
- **Now playing:** shows, plays and pauses the current song from most players
- **PC stats:** CPU and memory, plus load and temperature for NVIDIA graphics cards
- **Mute:** can be assigned to any top button
- **Clock:** appears after a minute without input, with sunlight that follows the time of day
- **Planet editor:** surface, colors, clouds, rings and more, with a text code to share your planet

## Controls

| Car Thing control | Keyboard in the preview | Does |
| --- | --- | --- |
| Turn the dial | Left and right arrows | Changes the volume, or moves through the launcher |
| Press the dial | Enter | Next app, open program, play or pause, or next reading |
| Top buttons 1 to 4 | 1 to 4 | Volume, launcher, now playing and PC stats, unless you change them in the editor |
| Back button | Esc | Back to volume |
| Tap a tile | Click a tile | Switches to it. Tap it again to press |

## Safety

Orbo only answers the PC it runs on. It can only open programs that you added to the launcher and that Windows lists in the Start menu. Shared planet codes hold looks, never programs.

Settings are saved in `%APPDATA%\Orbo\config.json`. The page loads its lettering from Google Fonts.

## Working on it

Sample data, on any computer with Python 3.11 or newer: `python -m orbo --demo`

Tests: `python -m unittest discover -s tests`

| File | Holds |
| --- | --- |
| `orbo/windows.py` | Everything that talks to Windows |
| `orbo/server.py` | The local web server |
| `orbo/config.py` | Saved settings |
| `orbo/demo.py` | Sample data |
| `web/index.html` | The Car Thing screen and the editor |

The planet is drawn with [Three.js](https://threejs.org), which is included under the MIT license.
