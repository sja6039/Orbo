# Orbo product requirements

What Orbo must do, what it won't, and the rules for building it without stopping to ask at every step.

> **Status (2026-12-31):** first draft, written from version 0.1.0 of the code. **Waiting for Sam's approval; merging the PR that adds this file approves it.** F-1 to F-6 describe what the code does in the browser preview. F-7 isn't built. Day-to-day status lives in the [README](../README.md#status-and-known-gaps).

## Goal

A Spotify Car Thing on the desk controls a Windows PC: volume, programs, music and PC readings, all shown on a planet its owner designed.

## Who uses it

One person with one Windows PC and one Car Thing beside it. There are no accounts or sign-ups. Other people can run their own copy and swap planet codes.

## Non-goals

These are out of scope. Don't build them unless this doc changes.

- A general dashboard for spare monitors. The browser page exists to preview the Car Thing screen and edit the planet.
- Phone and tablet versions
- Access from other computers on the network or the internet
- Running commands, scripts or files that aren't in the Start menu
- Controlling Macs or Linux PCs (they can run the demo)

## Interface

- **The screen is 800 x 480**, drawn at that size and scaled to fit in the browser.
- **The controls are a dial that turns and presses, a back button, four top buttons and touch.** Everything must be reachable with them.
- **Rings** show the current level, and **moons** are the apps playing sound.
- **The editor** is a page on the PC. Nothing is edited on the device screen.

## Features

Each feature has an ID that tickets in the [build plan](build-plan.md) refer to. A feature is done when every acceptance criterion holds.

### F-1 Volume

- Turning the dial changes the selected volume by 4 points a step, from 0 to 100.
- Pressing the dial selects the next one: the whole PC, then each app playing sound, up to six in all.
- Turning the dial from the music or PC stats view shows the volume briefly, then returns.
- Mute can be assigned to a top button. Turning the volume unmutes.
- Apps can be renamed or hidden in the editor.

### F-2 Launcher

- Holds up to six programs, picked from the Start menu in the editor.
- The dial moves through them and pressing opens the selected one.
- A program that isn't in the launcher, or that Windows no longer lists, is refused.

### F-3 Now playing

- Shows the title, artist and progress of Windows' current media session.
- Pressing the dial plays or pauses it.

### F-4 PC stats

- Shows CPU and memory, plus load and temperature with an NVIDIA graphics card.
- The sunlight turns warmer when a temperature reaches 80 degrees.

### F-5 Planet editor

- Changes the planet's surface, colors, clouds, rings and tilt, with starting planets and undo.
- A planet can be shared as text, which never includes programs, names or buttons.
- Settings survive a restart. A damaged settings file is kept, not overwritten.

### F-6 Clock

- After a minute without input, the screen shows the time and date.
- The sunlight follows the time of day. Any input wakes the screen.

### F-7 Runs on a real Car Thing *(not built)*

- The screen fills the Car Thing's display with no browser controls showing.
- The dial, dial press, back button, four top buttons and touch all do what the [README](../README.md#controls) says.
- Orbo returns by itself after the device or the PC restarts.
- A how-to takes someone from a stock Car Thing to a working Orbo, with a time estimate and how to undo it.

## Constraints

| Area | Constraint |
|---|---|
| PC | Windows, Python 3.11 or newer |
| Device | Spotify Car Thing |
| Network | The server listens on `127.0.0.1` only |
| Privacy | Settings stay on the PC. The page loads its lettering from Google Fonts; nothing else leaves the PC |

## Working on this without asking

### Decide alone

- Anything inside this PRD, the design decisions and the approved stack (see [design](orbo-design.md#tech-stack))
- Code structure, names, tests, layout details and wording
- Small, well-maintained libraries that replace meaningful work. Add a dated Decision to the design doc.
- The order of tickets within a stage
- Defaults for the open questions below

### Always ask Sam first

- Anything that costs money
- Changing this PRD: goals, non-goals, features or acceptance criteria
- Flashing or changing the software on a Car Thing
- Letting anything other than the PC itself reach the server
- Changing repo settings, visibility or the license

### Stop and ask when

- An acceptance criterion can't be met as written
- Two docs disagree and the order below doesn't settle it

When docs disagree: the newest dated **Decision** in [orbo-design.md](orbo-design.md) wins, then this PRD, then the build plan.

### How work flows

- One ticket per PR, branched from `main`. Claude opens the PR and does **not** merge it; Sam reviews and merges.
- While a PR waits, Claude moves to the next ticket that doesn't depend on it. If every remaining ticket depends on unmerged work, Claude stops and says so.

## Definition of done (every ticket)

- The ticket's acceptance criteria hold.
- All checks pass locally and in CI (see [contributing](contributing.md#checks-before-every-pr)).
- Tests for new behaviour sit with the code, and pass without Windows or network access.
- Docs changed in the same PR: README status table, [calling-orbo.md](calling-orbo.md) for any API change, and a dated Decision for any significant choice.
- The PR body follows the template (Summary, Docs, For review, Test plan).
- No secrets or personal settings in the diff.

## Open questions and their defaults

Build with the default; Sam can change it later.

| Question | Default |
|---|---|
| How does the Car Thing reach the server? | Over USB, so the server stays on `127.0.0.1`. M1-01 finds out how |
| Which software runs on the device? | None chosen. M1-01 compares the options and Sam picks before anything is flashed |
| Does the device need its lettering offline? | Assume yes; M1-03 bundles the fonts |
