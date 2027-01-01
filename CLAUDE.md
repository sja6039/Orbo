# Orbo: agent instructions

Orbo is a 3D planet interface for the Spotify Car Thing that controls a Windows PC: one Rust workspace with shared logic, the 800 x 480 screen, and a Windows app that previews the device and edits the planet. The Python version in `orbo/` and `web/` stays only until the Rust app is confirmed on Windows (M1-05).

## Read these first, in order

1. [docs/prd.md](docs/prd.md): what to build, what not to, and **when to decide alone vs. ask Sam**
2. [docs/orbo-design.md](docs/orbo-design.md): the stack and the dated decisions
3. [docs/build-plan.md](docs/build-plan.md): tickets, in order
4. [docs/contributing.md](docs/contributing.md): workflow, code conventions, checks
5. [docs/repo-layout.md](docs/repo-layout.md) when adding or moving code

When docs disagree, the newest dated Decision in the design doc wins, then the PRD, then the build plan.

## How to work

- One ticket per PR, branched from `main`, ticket ID in the title. **Open the PR; never merge it.** Then start the next ticket that doesn't depend on unmerged work.
- Finish each ticket to the PRD's [definition of done](docs/prd.md#definition-of-done-every-ticket), including docs in the same PR.
- Follow the PRD's "Decide alone" and "Always ask Sam first" lists. Record significant choices as a dated Decision in the design doc.

## Non-negotiable rules

1. **The Car Thing is the target.** The window on the PC is a preview of it. Never describe Orbo as a spare monitor dashboard.
2. **Never claim something works on the device until it has been tried on one.** Say what was tested and where.
3. **Everything is Rust.** No new Python, JavaScript or web pages. Don't add features to the Python version.
4. **Orbo opens only programs that are in the launcher and that Windows lists in the Start menu.** Programs are stored by ID, never as a command.
5. **Shared planet codes hold looks only**, never programs, buttons or names.
6. **Tests use the demo PC.** They never change the volume, open programs or touch the real settings file.
7. **The PC opens no network ports.** It connects to the Car Thing, and only on the USB network `10.42.1.x`. What they say is defined in `crates/orbo-core/src/wire.rs`.
8. **Secrets and personal settings stay out of Git**, including anyone's `config.json`.
