# Calling the Orbo server

How the screen and editor talk to the PC, and how to do the same from a script.

> **Status (2026-12-31):** describes the Python version, 0.1.0, only. The Rust app has no server. This page goes away with the Python version (M1-05).

## Address and checks

- `http://127.0.0.1:4747`, or another port with `--port`
- The `Host` header must be `127.0.0.1:<port>` or `localhost:<port>`. Anything else is a 403.
- Every `POST` needs the header `X-Orbo: 1` and a JSON object as its body, up to 100,000 bytes.

## Reading

| Endpoint | Returns |
|---|---|
| `GET /api/hello` | `{"app": "orbo"}`, to tell Orbo from another program on the port |
| `GET /api/state` | Everything the screen shows; see [State](#state) |
| `GET /api/config` | The saved settings and `rev`; see [Settings](#settings) |
| `GET /api/programs` | The Start menu as a list of `{id, name}` |

## Changing

Each returns `{"ok": true}` unless noted.

| Endpoint | Body | Does |
|---|---|---|
| `POST /api/volume` | `{"id": "spotify.exe", "level": 40}` | Sets one volume, 0 to 100. The `id` for the whole PC is `master` |
| `POST /api/mute` | `{"on": true}` | Mutes or unmutes the whole PC |
| `POST /api/play` | `{}` | Plays or pauses the current song |
| `POST /api/launch` | `{"id": "..."}` | Opens a program that's in the launcher |
| `POST /api/config` | Any of the settings below | Saves them and returns `{"rev": 2}`. Settings left out are kept |

## State

| Field | Holds |
|---|---|
| `rev` | Goes up with every save, so the page knows to fetch the settings again |
| `demo` | `true` with sample data |
| `volumes` | Up to six `{id, name, level}` |
| `muted` | Whether the whole PC is muted |
| `media` | `{title, artist, playing, pos, dur}` in seconds, or `null` |
| `pc` | List of `{name, text, pct}` |
| `errors` | Messages to show the user |

## Settings

| Field | Holds |
|---|---|
| `look` | `planet`, `layout` (`dash` or `simple`), `clock` (`12` or `24`), `font`, and four `buttons` |
| `apps` | Up to six launcher programs as `{id, name}` |
| `names` | New names for apps, by `id` |
| `hidden` | The `id` of each app left off the screen |

`buttons` are `volume`, `launch`, `music`, `pc` or `mute`. Values Orbo doesn't recognize are dropped, not refused.

## Errors

Errors are JSON: `{"error": "level must be 0 to 100"}`.

| Status | Means | Do |
|---|---|---|
| 400 | A value is missing or wrong, or the program can't be opened | Fix what the message names |
| 403 | Wrong `Host`, or no `X-Orbo` header | Call `127.0.0.1` or `localhost`, and send the header |
| 404 | No such address | Check the tables above |
| 413 | The body is over 100,000 bytes | Send less |
| 500 | Something failed on the PC | Read the message; for volume and music, check that Windows' own controls work |

## Try it with curl

**Time:** about a minute. Start sample data with `python -m orbo --demo`, then:

```sh
curl http://127.0.0.1:4747/api/state
curl -X POST http://127.0.0.1:4747/api/volume -H "X-Orbo: 1" -d '{"id": "master", "level": 30}'
```
