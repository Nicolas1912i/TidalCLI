---
name: tidal-cli
description: >
  Control TIDAL music from the shell: search the catalog, play music through a
  detached terminal player (mpv), manage the user's playlists and favorites,
  and send play/pause/next to the TIDAL desktop app. Use whenever the user asks
  to play, pause, skip, queue, or find music on TIDAL, or to manage their TIDAL
  playlists/favorites. Requires the `tidal` binary and a logged-in TIDAL account.
---

# tidal-cli — agent usage guide

`tidal` is a CLI for TIDAL. Everything an agent needs is invocable through
non-interactive shell commands. Read commands support `--json` (data on stdout,
diagnostics on stderr — always pipe-safe).

## Preflight (run once per session)

```sh
tidal auth status --json
```

- `{"logged_in": true, ...}` → proceed.
- `{"logged_in": false}` → STOP and ask the user to run `tidal auth login`
  themselves. It opens a browser and requires their interaction; do not run it
  unattended.

If the binary is missing, build/install it from this repo: `cargo install --path .`

## Exit codes (check these instead of parsing error text)

| Code | Meaning | Agent action |
|---|---|---|
| 0 | success | — |
| 1 | generic/API error | read stderr |
| 2 | not logged in | ask user to run `tidal auth login` |
| 3 | no active player | start one with `tidal play ...` |
| 4 | mpv not installed | ask user to install mpv (`brew install mpv` etc.) |

## Two playback targets — do not confuse them

- `tidal player ...` / `tidal play` → the **terminal player** (mpv) that this
  CLI owns. Default for "play X" requests.
- `tidal app ...` → the **TIDAL desktop application**. Only use when the user
  explicitly refers to the app they have open. On macOS this needs the terminal
  to have Accessibility permission and only sends media keys (no status readout).

## Command reference

### Search (read-only, safe)

```sh
tidal search "<query>" --type track|album|artist|playlist|all --limit N --json
```

JSON shape: `{"tracks":{"items":[{"id","title","artists":[{"name"}],"album":{"id","title"},"duration",...}]}, "albums":{...}, "artists":{...}, "playlists":{"items":[{"uuid","title",...}]}}`.
Track/album/artist IDs are integers; playlist IDs are UUID strings.

### Play / control the terminal player

```sh
tidal play "<query>"              # plays top matching track (fire-and-forget)
tidal play --track <id>
tidal play --album <id>           # queues the whole album
tidal play --playlist <uuid>
tidal play ... --quality low|high|lossless|max

tidal player pause | resume | toggle | next | prev
tidal player volume <0-100>
tidal player stop                 # quits mpv, clears queue
tidal player queue                # list queue (▶ marks current)
tidal player queue add "<query>"  # or --track/--album/--playlist
tidal player status --json
```

`player status --json` shape:

```json
{
  "paused": false,
  "position_seconds": 42.1,
  "volume": 100.0,
  "queue_index": 0,
  "queue_length": 10,
  "track": {"track_id": 16025251, "title": "...", "artist": "...", "duration": 126}
}
```

`play` replaces the current queue; `queue add` appends. The player is a
detached mpv process: commands return immediately and playback continues after
the shell exits. Queues cap at 100 tracks.

### Playlists

```sh
tidal playlist list --json
tidal playlist show <uuid> --json          # {"playlist":{...},"tracks":[...]}
tidal playlist create "<name>" --description "<text>" --json   # → uuid in output
tidal playlist add <uuid> --track <id> --track <id> ...
tidal playlist remove <uuid> --track <id>
```

### Favorites

```sh
tidal favorites tracks|albums|artists --json
tidal favorites add    --track <id> | --album <id> | --artist <id>
tidal favorites remove --track <id> | --album <id> | --artist <id>
```

### Desktop app (only on explicit user request)

```sh
tidal app play-pause | next | prev
tidal app status        # Linux/MPRIS only; errors elsewhere
```

## Recipes

**"Play <song>"** → `tidal play "<song>"`. Confirm with the stdout line
(`Playing: <title> — <artist>`); no need to poll status.

**"What's playing?"** → `tidal player status --json`; if exit code 3, nothing
is playing in the terminal player.

**"Add this song to my favorites"** (while terminal player is active) →
get `track.track_id` from `tidal player status --json`, then
`tidal favorites add --track <id>`.

**"Make me a playlist of X"** → `tidal playlist create` (capture the UUID),
search for tracks one query at a time (`--type track --limit 3`, pick best
match by title/artist), then a single `tidal playlist add <uuid> --track <id> --track <id> ...`.

**Play something from the user's library** → `tidal favorites tracks --json`
or `tidal playlist list --json`, choose, then `tidal play --track/--playlist ...`.

## Cautions

- `playlist remove`, `favorites remove`, and `player stop` are destructive to
  user state; only run them when clearly requested.
- Playlists cannot be deleted via this CLI (unofficial API limitation) —
  never create throwaway playlists in a user account without being asked.
- TIDAL stream URLs expire: on long sessions a queued track can fail late.
  Recover by re-running `tidal play`.
- `tidal auth login` and `tidal auth logout` change credentials — user-initiated only.
