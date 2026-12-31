# Orbo design

Why Orbo is built the way it is. For what it must do, see the [PRD](prd.md); for the order of work, the [build plan](build-plan.md).

> **Status (2026-12-31):** describes version 0.1.0. The connection to a real Car Thing isn't designed yet (M1-01).

## Core idea

The PC does the work and the screen only shows it. A small Python server reads and controls Windows. One web page draws the planet and turns dial, button and touch input into requests. The same page is the device screen (`/screen`) and the editor (`/`), so the preview can't drift from the real thing.

## Request flow

```mermaid
sequenceDiagram
    participant Page as web/index.html
    participant Server as orbo/server.py
    participant Backend as windows.py or demo.py
    loop every second
        Page->>Server: GET /api/state
        Server->>Backend: volumes, media, PC readings
        Backend-->>Server: current values
        Server-->>Page: state + settings revision
    end
    Page->>Server: POST /api/volume, mute, play or launch
    Server->>Server: check Host, X-Orbo header and values
    Server->>Backend: do it
```

When the settings revision goes up, the page fetches the settings again. That is how an edit in the editor reaches an open `/screen`.

## Tech stack

| Area | Choice |
|---|---|
| Language | Python 3.11 or newer |
| HTTP | Python's built-in `http.server` |
| Volume | `pycaw` |
| Current song | Windows media sessions through `winrt` |
| PC readings | `psutil`, plus `nvidia-smi` when it's installed |
| Programs | PowerShell's `Get-StartApps`, opened through `explorer.exe` |
| Screen and editor | One HTML file, no build step |
| Planet | Three.js r128, kept in the repo |
| Tests | Python's built-in `unittest` |
| Setup | `start.bat` with a virtual environment |

Every library beyond these needs a dated Decision below.

## Decisions

The first six were already in the code of version 0.1.0 and were written down on 2026-12-31. Their reasons come from the code and its comments, so Sam should correct any that are wrong.

### Decision: the server answers this PC only (recorded 2026-12-31)

It listens on `127.0.0.1`, refuses any other `Host` name, and needs an `X-Orbo` header on every change. Without the last two, a web page open in the same browser could try to change the volume or open programs.

- Trade-off: a Car Thing can't reach it over the network, so it needs another way in (M1-01).

### Decision: programs are IDs from the Start menu, never commands (recorded 2026-12-31)

The launcher stores the ID Windows gives each program. Before opening one, the server checks that it's in the launcher and that Windows still lists it.

- Trade-off: programs without a Start menu entry can't be added.

### Decision: one thread does all the audio work (recorded 2026-12-31)

Windows audio objects belong to the thread that made them, so every volume call goes through a single worker.

### Decision: a demo backend with the same methods (recorded 2026-12-31)

`--demo` swaps Windows for sample data, so the screen can be worked on and tested on any computer.

- Trade-off: tests don't cover `windows.py`. CI only checks that it imports.

### Decision: settings are one JSON file, cleaned on every read and write (recorded 2026-12-31)

Unknown keys and wrong types are dropped. Saves go to a temporary file first, so a crash can't leave half a file. An unreadable file is renamed to `config.broken.json`, not overwritten.

### Decision: one web page with no build step (recorded 2026-12-31)

The screen, editor and styles are all in `web/index.html`, and Three.js sits beside it. Running Orbo needs only Python.

- Trade-off: the file is dense and has no tests of its own.

### Decision: the same repo rules as KIT-1 (2026-12-31)

Sam asked for Orbo to follow KIT-1: the same docs, PR template, commit style, license and branch protection, so both repos work the same way.

- Different for now: checks are the tests only. `ruff` and strict `pyright` need changes across the existing code, so they get their own PR (M0-02).

## Gotchas

- **The real dial has nothing listening for it yet.** The page handles arrow keys anywhere, but it handles scrolling only over the on-screen dial, which `/screen` hides. If the device's dial sends scroll events, nothing will happen until M1-02.
- **The page needs a fairly new browser.** It uses `Object.hasOwn`, which arrived in Chrome 93. Check the device's browser in M1-01.
- **Fonts come from Google Fonts.** Without internet the page falls back to standard fonts.

## Open items

See [Open questions and their defaults](prd.md#open-questions-and-their-defaults) in the PRD.
