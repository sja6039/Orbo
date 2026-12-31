# Orbo

A tiny planet for your Spotify Car Thing that runs your Windows PC. Its rings show the volume, song progress or a PC reading, every app playing sound is a moon, and you design the planet yourself.

> **Status (2026-12-31):** version 0.1.0. The Windows app, the planet editor and the 800 x 480 Car Thing screen work today, in a browser on your PC. **Orbo does not load onto a real Car Thing yet**, and nothing here has been confirmed on the hardware. See [Status and known gaps](#status-and-known-gaps).

## Guides

| I want to... | Read |
|---|---|
| Know what Orbo must do, and what it won't | [docs/prd.md](docs/prd.md) |
| Know why it's built this way | [docs/orbo-design.md](docs/orbo-design.md) |
| See what gets built next | [docs/build-plan.md](docs/build-plan.md) |
| Call the Orbo server from a script | [docs/calling-orbo.md](docs/calling-orbo.md) |
| Find my way around the code, or add to it | [docs/repo-layout.md](docs/repo-layout.md) |
| Make a change and open a PR | [docs/contributing.md](docs/contributing.md) |

## How it works

```mermaid
sequenceDiagram
    actor You
    participant Screen as Car Thing screen (browser preview today)
    participant Server as Orbo server (your PC)
    participant Windows
    You->>Screen: Turn the dial
    Screen->>Server: New volume
    Server->>Windows: Set it
    loop every second
        Screen->>Server: What's happening?
        Server->>Windows: Volumes, song, PC readings
        Server-->>Screen: Current values
    end
    Screen-->>You: Rings and moons move
```

The screen only shows and asks. The server on your PC does the work, and answers only that PC.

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

## Run it

You need Windows and [Python](https://www.python.org/downloads/) 3.11 or newer. It takes about 5 minutes the first time.

1. Download this repo.
2. Double-click `start.bat`. The first run takes a minute to set up.

The editor and Car Thing preview open at http://127.0.0.1:4747. The device screen on its own is at http://127.0.0.1:4747/screen.

**With sample data**, on any computer with Python 3.11 or newer and nothing to install:

```sh
python -m orbo --demo
```

## Safety

Orbo only answers the PC it runs on. It can only open programs that you added to the launcher and that Windows lists in the Start menu. Shared planet codes hold looks, never programs.

Settings are saved in `%APPDATA%\Orbo\config.json`. The page loads its lettering from Google Fonts.

## Repo layout

| Folder | What's there |
|---|---|
| `orbo/` | Python server: Windows controls, settings, sample data |
| `web/` | The Car Thing screen and the editor, drawn with [Three.js](https://threejs.org) (MIT) |
| `tests/` | Server and settings tests |
| `docs/` | One doc per job (see Guides) |

Full tree and the recipes for adding things: [docs/repo-layout.md](docs/repo-layout.md).

## Tests and checks

Every PR runs the tests on Linux and Windows in CI (`.github/workflows/checks.yml`), and `main` only accepts PRs that pass. The command to run them yourself is in [docs/contributing.md](docs/contributing.md#checks-before-every-pr).

## Status and known gaps

| Area | Browser preview | Real Car Thing |
|---|---|---|
| Volume, launcher, now playing, PC stats, clock | Built | Not yet |
| Planet editor | Built; stays on the PC | n/a |
| Dial, back button and top buttons | On-screen controls and keyboard | Not yet (M1-02) |
| Touch | Tiles and planet | Not yet (M1-01) |
| Getting Orbo onto the device | n/a | Not yet (M1-01, M1-05) |

Known gaps (2026-12-31): the app still says "spare monitor" and "runs your desk" in a few places (M0-03), and CI doesn't check format, lint or types yet (M0-02).

## Contributing

Branch from `main`, one ticket per PR, Conventional Commits, and docs change in the same PR as the behaviour. Full rules: [docs/contributing.md](docs/contributing.md).

## License

[MIT](LICENSE)
