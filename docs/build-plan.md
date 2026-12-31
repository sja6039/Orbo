# Orbo build plan

The order of work. Each ticket is one PR; its ID goes in the PR title (`M1-02: Read the real dial`). Features (F-n) are defined in the [PRD](prd.md).

> **Status (2026-12-31):** version 0.1.0 covers F-1 to F-6 in the browser preview. M0-01 is the PR that adds this file. Stages 0 and 1 are a proposal until Sam merges it.

## Stage 0: Setup

| Ticket | Work | Done when |
|---|---|---|
| M0-01 | Repo rules from KIT-1: docs, PR template, license, CI and branch protection | A PR runs the tests on Linux and Windows, and `main` only accepts PRs that pass |
| M0-02 | Format, lint and strict type checks as in KIT-1 (`ruff`, `pyright`), with the existing code brought in line | CI runs all three and they pass |
| M0-03 | Replace the old "spare monitor" and "runs your desk" wording in the app | The editor page, startup message and command help describe the Car Thing |

## Stage 1: A real Car Thing (F-7)

| Ticket | Work | Done when |
|---|---|---|
| M1-01 | Find out what the device can run: its software options, its browser version, how it reaches the PC over USB, and what the dial and buttons send. Nothing is flashed without Sam | A dated Decision in the design doc, with what was tested on a device |
| M1-02 | Read the real dial and buttons on `/screen` | Every control in the README table works on the device |
| M1-03 | Make the page run on the device's browser: supported JavaScript, bundled fonts, smooth planet | `/screen` loads on the device, and its frame rate is recorded in the README |
| M1-04 | Start by itself and reconnect | Orbo comes back after restarting the device and after restarting the PC |
| M1-05 | How-to: from a stock Car Thing to a working Orbo, and back | Sam follows it start to finish |

## Stage 2: Later (needs a PRD change first)

Nothing yet.
