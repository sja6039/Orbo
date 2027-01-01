# Orbo

A tiny planet for your Spotify Car Thing that runs your Windows PC. Its rings show the volume, song progress or a PC reading, every app playing sound is a moon, and you design the planet yourself. Written in Rust.

> **Status (2027-01-01):** version 0.2.0, rewritten in Rust. The planet, editor, Car Thing preview and Car Thing app work with sample data. **The Windows controls are built but haven't been tried on a real PC yet**, and **Orbo does not load onto a real Car Thing yet**. See [Status and known gaps](#status-and-known-gaps).

## Guides

| I want to... | Read |
|---|---|
| Know what Orbo must do, and what it won't | [docs/prd.md](docs/prd.md) |
| Know why it's built this way | [docs/orbo-design.md](docs/orbo-design.md) |
| See what gets built next | [docs/build-plan.md](docs/build-plan.md) |
| Find my way around the code, or add to it | [docs/repo-layout.md](docs/repo-layout.md) |
| Make a change and open a PR | [docs/contributing.md](docs/contributing.md) |

## How it works

```mermaid
sequenceDiagram
    actor You
    participant Screen as Car Thing (or the preview)
    participant Orbo as Orbo on your PC
    participant Windows
    You->>Screen: Turn the dial
    Screen->>Orbo: New volume
    Orbo->>Windows: Set it
    loop every second
        Windows-->>Orbo: Volumes, song, PC readings
        Orbo-->>Screen: Current values
    end
    Screen-->>You: Rings and moons move
```

The preview on your PC and the Car Thing app share the same screen code.

## What it does

- **Volume:** turns the whole PC or any one app up and down
- **Launcher:** opens up to six programs from your Start menu
- **Now playing:** shows, plays and pauses the current song from most players
- **PC stats:** CPU and memory, plus load and temperature for NVIDIA graphics cards
- **Mute:** can be assigned to any top button
- **Clock:** appears after a minute without input, with sunlight that follows the time of day
- **Planet editor:** surface, colors, clouds, rings and more, with a text code to share your planet

## Controls

| Car Thing control | In the preview | Does |
| --- | --- | --- |
| Turn the dial | Left and right arrows, or drag or scroll on the dial | Changes the volume, or moves through the launcher |
| Press the dial | Enter, or click the dial | Next app, open program, play or pause, or next reading |
| Top buttons 1 to 4 | 1 to 4, or click them | Volume, launcher, now playing and PC stats, unless you change them in the editor |
| Back button | Esc, or click it | Back to volume |
| Fifth top button | M, in the Car Thing app | Mute |
| Tap a tile | Click a tile | Switches to it. Tap it again to press |

## Run it

**Without building it** (Windows, about 2 minutes): open the newest passing run under [Actions](https://github.com/sja6039/Orbo/actions/workflows/checks.yml), download `orbo-windows`, unzip it and run `orbo.exe`. You need to be signed in to GitHub. The file isn't signed, so Windows may warn you the first time: choose **More info**, then **Run anyway**.

**From the code**, with [Rust](https://rustup.rs) (a few minutes the first time):

```sh
cargo run --release              # Windows
cargo run --release -- --demo    # any computer: sample data, changes nothing, saves nothing
```

**The Car Thing app on a computer:** run `cargo run --release -p orbo-device`, then start the demo in a second terminal. They find each other.

The older Python version still starts with `start.bat`. It goes away once the Rust one is confirmed on Windows (M1-05). Both use the same settings file, so don't run them together.

## Safety

Orbo opens no network ports on your PC. It connects to the Car Thing over the USB cable and ignores anything that isn't on that cable's own network. It can only open programs that you added to the launcher and that Windows lists in the Start menu. Shared planet codes hold looks, never programs.

Settings are saved in `%APPDATA%\Orbo\config.json`. Nothing leaves your PC.

## Repo layout

| Folder | What's there |
|---|---|
| `crates/orbo-core/` | Settings, controls, the planet's surface and sample data |
| `crates/orbo-screen/` | The 800 x 480 screen: planet, text and tiles |
| `crates/orbo-device/` | The Car Thing app |
| `crates/orbo-app/` | The Windows app: preview, editor and PC controls |
| `docs/` | One doc per job (see Guides) |
| `orbo/`, `web/`, `tests/` | The Python version, until M1-05 |

Full tree and the recipes for adding things: [docs/repo-layout.md](docs/repo-layout.md).

## Tests and checks

Every PR is formatted, linted and tested on Linux and Windows in CI (`.github/workflows/checks.yml`), and `main` only accepts PRs that pass. The commands to run them yourself are in [docs/contributing.md](docs/contributing.md#checks-before-every-pr).

## Status and known gaps

| Area | Demo | Windows | Real Car Thing |
|---|---|---|---|
| Planet, tiles, clock and editor | Works | Same code, not tried yet (M1-04) | Built, never run on one (M2-03) |
| Volume, mute, launcher, music, PC stats | Works with sample data | Built, not tried yet (M1-04) | Built, never run on one (M2-03) |
| Dial, buttons and touch | On-screen and keyboard | On-screen and keyboard | Built, never run on one (M2-03) |
| Getting Orbo onto the device | n/a | n/a | Not yet (M2-02, M2-05) |

## Contributing

Branch from `main`, one ticket per PR, Conventional Commits, and docs change in the same PR as the behaviour. Full rules: [docs/contributing.md](docs/contributing.md).

## License

[MIT](LICENSE). The bundled fonts use the SIL Open Font License; their licenses are in `crates/orbo-screen/fonts/`.
