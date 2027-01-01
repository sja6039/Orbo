# Orbo design

Why Orbo is built the way it is. For what it must do, see the [PRD](prd.md); for the order of work, the [build plan](build-plan.md).

> **Status (2027-01-01):** describes the Rust version, 0.2.0. The Car Thing app and its link are built, but nothing has run on a real device yet (M2-03). The Python version is still in the repo until M1-05.

## Core idea

One screen, drawn by one piece of code, wherever it runs. `orbo-core` decides what every control does, and `orbo-screen` draws the 800 x 480 result. The PC app puts that screen inside a picture of a Car Thing. The device app, `orbo-device`, puts the same screen on the real one, so the preview can't drift from the device.

## How it fits together

```mermaid
flowchart LR
    Dial["Dial, buttons, touch"] --> Controls
    subgraph core [orbo-core]
        Controls["Controls: new state + commands"]
        Settings
        Surface["Planet surface"]
    end
    subgraph app [orbo-app]
        Link["Link: worker threads"]
        Editor
        Windows["windows.rs or the demo"]
    end
    Controls --> Screen["orbo-screen: planet, text, tiles"]
    Surface --> Screen
    Editor --> Settings --> Screen
    Controls -- commands --> Link --> Windows
    Windows -- readings every second --> Link --> Controls
```

On the Car Thing, `orbo-device` runs the same controls and screen. The two talk over the USB cable:

```mermaid
sequenceDiagram
    participant PC as orbo (PC)
    participant Device as orbo-device (Car Thing)
    PC->>Device: Connect to orbo.local:7276
    loop every second, and after every edit
        PC->>Device: Settings, readings and the time
        Device-->>PC: Still here
    end
    Device->>PC: Command (volume, mute, play, open)
```

Drawing never waits for Windows. Volume and mute run on one worker thread, and listing and opening programs on another. The current song and PC readings are watched on their own threads.

## Tech stack

| Area | Choice |
|---|---|
| Language | Rust (2024 edition) |
| Window, editor and text | `eframe` / `egui` with OpenGL |
| Planet | Our own OpenGL shader, with `glam` for the maths |
| Windows volume and current song | Microsoft's `windows` crate |
| CPU and memory | `sysinfo` |
| Graphics card | `nvidia-smi`, when it's installed |
| Programs | PowerShell's `Get-StartApps`, opened through `explorer.exe` |
| Settings and device messages | JSON with `serde` and `serde_json`; settings are saved through `tempfile` |
| Car Thing | Linux from [yocto-superbird](https://github.com/JoeyEamigh/yocto-superbird), with Weston for the display |
| Clock | `chrono` |
| Lettering | Inter Tight, Jost and IBM Plex Mono, built into the app (SIL Open Font License) |
| Checks | `cargo fmt`, `cargo clippy`, `cargo test` |

Every library beyond these needs a dated Decision below.

## Decisions

### Decision: everything in Rust (2026-12-31)

Sam asked for all of Orbo in Rust: the PC app, the editor and the Car Thing screen. The Car Thing has little memory and a weak graphics chip, so a native app should suit it better than a page in a browser. On the PC, Orbo becomes one file with nothing else to install.

- Trade-off: a full rewrite, and a native app needs custom software on the device.
- Set aside: Rust on the PC with the web page kept for the screen (less work, but the browser stays); WebAssembly (still limited by the device's browser).
- To undo: version 0.1.0 is in Git history.

### Decision: the window replaces the web server (2026-12-31)

The old version served a page on `127.0.0.1`, so it had to guard against other web pages. The app calls its own code directly, so there is no port to guard.

- Trade-off: the screen can't be opened in a browser any more, and scripts can't call Orbo. The device link (below) is for the device alone.

### Decision: the planet is one shader (2026-12-31)

For each pixel, the shader works out whether it sees the planet, a moon, the rings or the sky. The old version drew 22,000 ring particles and several meshes with Three.js. One pass has no meshes to load, and OpenGL ES 3, which small devices use, can run it.

- Trade-off: the cost grows with the number of pixels. M2-03 measures it on the device.
- The surface maths matches 0.1.0, and a test checks it against values from the old code. Light, ring dust and stars are close but not identical.

### Decision: controls return a new state and a list of commands (2026-12-31)

`Controls::step` takes an input and the time, and returns what changed and what to tell the PC. It touches nothing else, so every rule about the dial is tested without a window.

### Decision: modern Linux and Weston on the Car Thing (2027-01-01)

yocto-superbird has a current Linux kernel, an open graphics driver, USB networking, and drivers for the dial, buttons and touch. Weston, its display manager, turns the picture for the portrait panel and passes the controls on as a mouse wheel, keys and touch. So `orbo-device` is an ordinary window, and it can be tried on any computer.

- Trade-off: installing it erases Spotify's software, and Weston uses some memory and graphics time.
- Set aside: the stock software (old closed drivers, and it needs patching to run anything else); drawing without Weston (we'd have to handle rotation and input ourselves).
- Not tested on a device. If the planet is too slow, first draw it at a lower resolution.

### Decision: the PC connects to the Car Thing (2027-01-01)

The Car Thing listens on port 7276 and the PC finds it as `orbo.local`. The PC opens no port, so Windows has no firewall question to ask. Each message is one line of JSON.

- The PC only accepts an address on the device's USB network, `10.42.1.x`. Otherwise another computer at home could answer to that name and control the PC.
- The PC checks commands from the device the same way as its own, so the device can only open programs in the launcher.
- The PC keeps the settings and the time. The device stores nothing.
- Trade-off: the preview and the device each have their own page and selected moon.

### Decision: programs are IDs from the Start menu, never commands (recorded 2026-12-31)

The launcher stores the ID Windows gives each program. Before opening one, Orbo checks that it's in the launcher and that Windows still lists it.

- Trade-off: programs without a Start menu entry can't be added.

### Decision: one thread does all the volume work (recorded 2026-12-31)

It keeps a slow sound device from freezing the screen, and a fast dial only sends its last level.

### Decision: settings keep the 0.1.0 file (2026-12-31)

Same place, same JSON, so planets and launchers carry over. Unknown or damaged values become defaults. Saves go to a temporary file first, and an unreadable file is renamed to `config.broken.json`. A lock file stops two copies from overwriting each other.

### Decision: the demo saves nothing (2026-12-31)

`--demo` starts from defaults and forgets everything when it closes, so trying things can't change real settings. In 0.1.0 it shared the real file.

### Decision: the same repo rules as KIT-1 (2026-12-31)

Sam asked for Orbo to follow KIT-1: the same docs, PR template, commit style, license and branch protection, so both repos work the same way.

## Gotchas

- **OpenGL 3.1 on the Car Thing:** its open graphics driver stops there, and eframe asks for desktop OpenGL first. `planet.rs` picks a shader version to match, so the shader must stay within GLSL 1.40.
- **Letters the bundled fonts lack:** they cover Latin text only. On Windows, Orbo also loads Segoe UI and Windows' Japanese, Korean and Chinese fonts, so song titles in those languages show. On other systems, including the Car Thing, some letters show as boxes.
- **Set text colors per widget:** egui's `override_text_color` also recolors selected buttons, which made their text black on black.

## Open items

See [Open questions and their defaults](prd.md#open-questions-and-their-defaults) in the PRD.
