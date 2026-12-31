# Repo layout

Where things live, and the recipes for adding to Orbo.

> **Status (2026-12-31):** matches version 0.1.0.

## Tree

```text
orbo/
  README.md                 # front door: what, guides, status
  CLAUDE.md                 # rules for coding agents
  LICENSE                   # MIT
  start.bat                 # sets up and starts Orbo on Windows
  requirements.txt          # Windows libraries; the demo and tests need none
  orbo/                     # Python server, runs on the PC
    __main__.py             # command line options, starts the server
    server.py               # addresses, safety checks, and Hub, which joins the backend to the settings
    config.py               # the settings file and cleaning (saved in %APPDATA%\Orbo)
    windows.py              # everything that talks to Windows
    demo.py                 # the same methods with sample data
  web/
    index.html              # the Car Thing screen and the editor
    three.min.js            # Three.js r128 (MIT)
  tests/
    test_orbo.py            # server and settings tests, on the demo backend
  docs/                     # one doc per job (see README Guides)
  .github/
    pull_request_template.md
    workflows/checks.yml    # the tests, on every PR
```

## Rules

| File | Rule |
|---|---|
| `orbo/windows.py` | The only file that touches Windows. Each public method also exists in `demo.py` |
| `orbo/server.py` | Checks every value before it reaches the backend |
| `orbo/config.py` | Every new setting gets a cleaning rule, or it's dropped on save |
| `web/index.html` | Must work at 800 x 480 with only the dial, buttons and touch |
| `web/three.min.js` | Never edited by hand |

## Recipe: add a page for the top buttons

1. Add its key to `ACTIONS` in `orbo/config.py`, or saved buttons that use it are dropped.
2. Add the same key and a label to `ACT` in `web/index.html`.
3. Draw it in `draw()`, set its ring level in `frame()`, and handle the dial in `doTurn()` and `doPress()`.
4. If it needs new data, add a method to both `windows.py` and `demo.py`, and return it from `Hub.state()`.
5. Add a test, and update [calling-orbo.md](calling-orbo.md) if the API changed.

## Recipe: add a planet setting

1. Add a slider to `SL` or a color to `CO` in `web/index.html`, and a default for it. The server already keeps any number or color on the planet.
2. Use it in `surface()` or `make3()`.
