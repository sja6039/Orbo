# Contributing

How a change gets from an idea to `main`. The same rules apply to people and to coding agents, and they match KIT-1's.

> **Status (2026-12-31):** workflow adopted from [KIT-1](https://github.com/sja6039/kit-1). CI formats, lints and tests the Rust code on Linux and Windows, and builds `orbo.exe`.

## Workflow

1. Pick the next ticket from the [build plan](build-plan.md).
2. Branch from `main`: `feature/<desc>`, `fix/<desc>`, `chore/<desc>` or `docs/<desc>`.
3. Commit with [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `chore:`, `refactor:`, `test:`), one logical change per commit. The body says why.
4. Run the checks below.
5. Open a PR into `main` titled with the ticket ID (`M2-02: Build the Linux image`), using the PR template. Work without a ticket uses the commit type instead (`docs: ...`).
6. Sam reviews and merges. Nobody pushes to `main` directly.

## Code conventions

**Shape of the code**

- Dependencies come in as arguments, including the clock. Nothing touches Windows or the network in tests.
- Everything that talks to Windows stays in `crates/orbo-app/src/windows.rs`.
- Logic goes in `orbo-core` as functions that return new values, so it tests fast and the device app can reuse it.
- `unsafe` is only for Windows and OpenGL calls.

**Errors**

- Things that can fail return a `Result`. `unwrap` is a lint error outside tests.
- Messages are written for the person at the desk: say what to do, not what broke inside.
- One missing feature (no music player, no NVIDIA card) never stops the rest of Orbo.

**Comments**

- Comments say why, not what.
- Constants and thresholds carry their reason.

**Tests**

- Tests sit at the bottom of the file they test and use the demo PC.
- A behaviour change and its tests land in the same commit. Never skip a test to get a green build.

## Checks before every PR

CI runs these on every PR; both jobs must pass before `main` accepts it.

**Time:** a few minutes the first time, then seconds.

```sh
# Any computer with Rust (https://rustup.rs)
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

To check the Windows code from a Mac or Linux:

```sh
rustup target add x86_64-pc-windows-msvc
cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings
```

CI also lists programs and reads CPU and memory on a real Windows machine (`cargo test -p orbo-app -- --ignored`). It has no speakers, music or graphics card, so it can't prove that volume, launching or music work. Try those by hand after changing `windows.rs`.

## PR body

The [template](../.github/pull_request_template.md) asks for:

- **Summary:** the problem in a sentence or two, then a bullet per behaviour change.
- **Docs:** which docs changed. A behaviour change with no doc change is incomplete.
- **For review:** trade-offs, known gaps, anything to push on.
- **Test plan:** checkboxes for what to verify after merge.

## Secrets and personal data

- Orbo needs no secrets today. If that changes, names go in `.env_example` and values in `.env`, which Git ignores.
- Never commit a real `config.json`: it lists the programs on someone's PC.
- GitHub push protection blocks known key formats, but it's a backstop, not the plan.

## Writing style

Docs, commits, PR bodies and comments all follow the same rules: lead with the point, plain words, tables for anything compared or looked up, every failure says what to do, date every status and decision, and give time estimates on how-tos.
