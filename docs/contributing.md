# Contributing

How a change gets from an idea to `main`. The same rules apply to people and to coding agents, and they match KIT-1's.

> **Status (2026-12-31):** workflow adopted from [KIT-1](https://github.com/sja6039/kit-1). CI runs the tests on Linux and Windows. Format, lint and type checks arrive with ticket M0-02.

## Workflow

1. Pick the next ticket from the [build plan](build-plan.md).
2. Branch from `main`: `feature/<desc>`, `fix/<desc>`, `chore/<desc>` or `docs/<desc>`.
3. Commit with [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `chore:`, `refactor:`, `test:`), one logical change per commit. The body says why.
4. Run the checks below.
5. Open a PR into `main` titled with the ticket ID (`M1-02: Read the real dial`), using the PR template. Work without a ticket uses the commit type instead (`docs: ...`).
6. Sam reviews and merges. Nobody pushes to `main` directly.

## Code conventions

New and changed code follows these. Code from version 0.1.0 predates them; M0-02 brings it in line.

**Shape of the code**

- Dependencies come in as arguments, like the backend that `Hub` takes. Nothing touches Windows or the network in tests.
- Everything that talks to Windows stays in `orbo/windows.py`, with a matching method in `orbo/demo.py`.
- Pure logic, like cleaning saved settings, stays free of I/O so it tests fast.
- Python: type hints everywhere.

**Errors**

- A bad request is a 400, a refused one a 403, and a real failure a 500, each with `{"error": "..."}`. See [calling-orbo.md](calling-orbo.md#errors).
- Messages are written for the person at the desk: say what to do, not what broke inside.
- One missing feature (no music player, no NVIDIA card) never stops the rest of Orbo.

**Comments**

- Comments say why, not what.
- Constants and thresholds carry their reason.

**Tests**

- Tests live in `tests/` and use the demo backend.
- A behaviour change and its tests land in the same commit. Never skip a test to get a green build.

## Checks before every PR

CI runs these on every PR; both jobs must pass before `main` accepts it.

**Time:** about 10 seconds locally.

```sh
# Any computer with Python 3.11 or newer; nothing to install
python -m unittest discover -s tests
```

On Windows, CI also installs `requirements.txt` and imports `orbo.windows`. That catches a broken dependency, but it doesn't prove volume, launching or music work. Try those by hand after changing `orbo/windows.py`.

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
