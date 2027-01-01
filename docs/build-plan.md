# Orbo build plan

The order of work. Each ticket is one PR; its ID goes in the PR title (`M2-02: Build the Linux image`). Features (F-n) are defined in the [PRD](prd.md).

> **Status (2027-01-01):** Sam chose Rust for everything, so stage 1 is new and the Car Thing work moved to stage 2. M0-01 and M1-01 to M1-03 are done. **Next: M1-04, on Sam's PC**, and M2-02, the Linux image.

## Stage 0: Setup

| Ticket | Work | Done when |
|---|---|---|
| M0-01 | Repo rules from KIT-1: docs, PR template, license, CI and branch protection | A PR runs the tests on Linux and Windows, and `main` only accepts PRs that pass |

M0-02 (Python lint and types) and M0-03 (old wording in the Python app) were dropped on 2026-12-31, because the Python version is going away.

## Stage 1: Everything in Rust (F-1 to F-6)

M1-01 to M1-03 share one PR, because none of them can be tried without the others.

| Ticket | Work | Done when |
|---|---|---|
| M1-01 | `orbo-core`: settings, controls, planet surface and demo PC | It reads settings saved by 0.1.0, and saved planets keep their shape |
| M1-02 | `orbo-screen`: the planet, text and tiles at 800 x 480 | Every page and layout draws in the demo |
| M1-03 | `orbo-app`: preview, editor and Windows controls | CI builds `orbo.exe` and `--demo` runs |
| M1-04 | (Sam) Try `orbo.exe` on Windows: volume, mute, launcher, music, PC stats, and settings kept from 0.1.0 | All six work, or each problem has a ticket |
| M1-05 | Remove the Python version: `orbo/`, `web/`, `tests/`, `start.bat`, `requirements.txt` and `docs/calling-orbo.md` | Only Rust is left, and CI and the README say so |

## Stage 2: A real Car Thing (F-7)

| Ticket | Work | Done when |
|---|---|---|
| M2-01 | `orbo-device` and its link to the PC: the same screen in a native app that reads the dial, buttons and touch. **Built; tested in a Linux container, not on a device** | The app shows a real PC's readings, and a command from it changes the PC |
| M2-02 | A Linux image with Orbo in it, based on yocto-superbird, with the hostname `orbo` | One file that `flashthing-cli` can install |
| M2-03 | (Sam approves first) Install it. Check Windows 11 finds the device, every control in the README table, and the dial's direction | The real dial changes the volume, and the frame rate (`orbo-device --fps`) is recorded in the README |
| M2-04 | Start by itself and reconnect | Orbo comes back after restarting the device and after restarting the PC |
| M2-05 | How-to: from a stock Car Thing to a working Orbo, and back | Sam follows it start to finish |

## Stage 3: Later (needs a PRD change first)

Nothing yet.
