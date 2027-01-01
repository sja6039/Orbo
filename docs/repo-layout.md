# Repo layout

Where things live, and the recipes for adding to Orbo.

> **Status (2026-12-31):** matches version 0.2.0, with the Python version still beside it until M1-05.

## Tree

```text
orbo/
  README.md                 # front door: what, guides, status
  CLAUDE.md                 # rules for coding agents
  LICENSE                   # MIT
  Cargo.toml                # the workspace: versions, lints, build settings
  crates/
    orbo-core/src/          # no window, graphics or Windows calls
      controls.rs           # what the dial, buttons and touch do
      look.rs               # the planet and screen options, presets and sharing
      settings.rs           # the settings file
      surface.rs            # paints the planet's surface into textures
      backend.rs            # what Orbo needs from a PC, and the launch check
      demo.rs               # a PC with sample data
      wire.rs               # what the PC and the Car Thing say to each other
    orbo-screen/            # the 800 x 480 screen
      src/lib.rs            # motion, touch, and one frame from start to finish
      src/planet.rs         # OpenGL setup and moon positions
      src/planet.frag       # the planet, rings, moons and sky
      src/hud.rs            # text and tiles
      src/text.rs           # lettering
      fonts/                # bundled fonts and their licenses
    orbo-device/src/        # the Car Thing app
      app.rs                # the window, dial and buttons
      pc.rs                 # waits for the PC and sends it commands
    orbo-app/src/           # the Windows app
      main.rs               # options and startup
      app.rs                # the window, saving and undo
      device.rs             # the picture of a Car Thing with a working dial
      editor.rs             # the panel on the right
      link.rs               # worker threads between the screen and the PC
      car_thing.rs          # finds the Car Thing and talks to it
      windows.rs            # everything that talks to Windows
  docs/                     # one doc per job (see README Guides)
  .github/
    pull_request_template.md
    workflows/checks.yml    # every check, on every PR, and the orbo.exe download

  orbo/ web/ tests/ start.bat requirements.txt   # the Python version, removed in M1-05
```

## Rules

| Place | Rule |
|---|---|
| `orbo-core` | No window, graphics or Windows calls. The clock comes in as an argument |
| `orbo-screen` | Draws and reports touches; never decides what a control does. It must run on the device, so no Windows calls |
| `windows.rs` | The only file that calls Windows |
| `settings.rs` | Every new setting is read, cleaned and written here, with a test |

## Recipe: add a planet slider

1. Add the field to `Planet` and a line to `SLIDERS` in `look.rs`, with a value for Terra. Saving, sharing and the editor pick it up.
2. Use it in `surface.rs`, or pass it to the shader through `Scene`.
3. If it doesn't change the surface, clear it in `surface_only()` in `orbo-screen/src/lib.rs`, so dragging it doesn't repaint the planet.

## Recipe: add a page for the top buttons

1. Add it to `Action` in `look.rs` and `Page` in `controls.rs`. The compiler then lists every place that has to handle it.
2. Say what turning, pressing and the ring do in `controls.rs`, with tests.
3. Draw it in `hud.rs`.
4. If it needs new data, add it to `Live`, `demo.rs` and `windows.rs`.
