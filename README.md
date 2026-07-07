# tidal-cli

Cross-platform CLI (macOS / Linux / Windows) to control [TIDAL](https://tidal.com) from your terminal:

- **Search** tracks, albums, artists and playlists
- **Play music in the terminal** (streams through mpv, up to lossless/hi-res quality)
- **Manage your playlists and favorites**
- **Control the TIDAL desktop app** (play/pause/next/previous)

> Not affiliated with TIDAL. Uses the unofficial API and requires an active subscription.

---

## How it works

The app is made of four pieces:

```
┌────────────────────────────────────────────────────────────┐
│  tidal (CLI, Rust)                                         │
│                                                            │
│  auth / search / playlist / favorites                      │
│      └── tidalrs ──────────► api.tidal.com (unofficial API)│
│                                                            │
│  play / player ...                                         │
│      ├── tidalrs ──────────► streaming URLs                │
│      └── JSON IPC ─────────► mpv (independent process)     │
│                                                            │
│  app play-pause/next/prev                                  │
│      ├── enigo (macOS/Win) ► system media keys             │
│      └── mpris (Linux) ────► desktop app via D-Bus         │
└────────────────────────────────────────────────────────────┘
```

1. **Authentication (OAuth2 device flow).** `tidal auth login` opens your browser with a code; once you authorize, the tokens are stored in the config directory with `0600` permissions and refreshed automatically on every use. Your password is never stored.

2. **Catalog and library.** Search, playlists and favorites talk directly to the TIDAL API through the [`tidalrs`](https://crates.io/crates/tidalrs) crate.

3. **Terminal playback.** `tidal play` resolves the streaming URLs and launches **mpv** as an independent, detached process (`--idle`, no window), controlled over its JSON IPC socket. The CLI returns immediately; the music keeps playing. Any later invocation (`pause`, `next`, `status`, …) connects to the same socket. The queue is mirrored to a `queue.json` file so titles/artists can be shown without hitting the API again.

4. **Desktop app control.** On macOS/Windows it synthesizes the system media keys; on Linux it speaks MPRIS (D-Bus) to the TIDAL desktop app (e.g. [tidal-hifi](https://github.com/Mastermindzh/tidal-hifi)).

### Files it creates

| File | Location (macOS / Linux / Windows) | Contents |
|---|---|---|
| `tokens.json` | `~/Library/Application Support/tidal-cli/` / `~/.config/tidal-cli/` / `%APPDATA%\tidal-cli\` | Session tokens (mode `0600`) |
| `config.json` | same | Optional configuration |
| `mpv.sock` + `queue.json` | `~/Library/Caches/tidal-cli/run/` / `$XDG_RUNTIME_DIR/tidal-cli/` / named pipe `\\.\pipe\tidal-cli-mpv` | Playback state (ephemeral) |

---

## Build dependencies

Common to all platforms:

- **Rust** (stable toolchain, 2021 edition): https://rustup.rs
- A **C compiler** (required by the `ring` dependency of the TLS stack)

Per platform:

| Platform | To build | To run |
|---|---|---|
| **macOS** | Xcode Command Line Tools (`xcode-select --install`) | `brew install mpv` |
| **Linux (Debian/Ubuntu)** | `sudo apt install build-essential pkg-config libdbus-1-dev` (D-Bus is required by the MPRIS support) | `sudo apt install mpv` |
| **Linux (Fedora)** | `sudo dnf install gcc pkg-config dbus-devel` | `sudo dnf install mpv` |
| **Windows** | Visual Studio Build Tools ("Desktop development with C++" workload) | `winget install mpv` |

Notes:

- TLS uses `rustls`: OpenSSL is **not** needed on any platform.
- **Build Windows natively on Windows.** Cross-compiling from macOS/Linux fails in `ring` due to the missing Windows C toolchain.
- mpv is only needed for terminal playback; every other command works without it.

---

## Build guide

```sh
git clone <this-repo> && cd TidalCLI    # or just cd into the directory

# Release build
cargo build --release
# → binary at target/release/tidal (~4 MB)

# Or install it straight into ~/.cargo/bin (on your PATH)
cargo install --path .
```

Quick check:

```sh
tidal --help          # full command tree
tidal auth status     # "Not logged in. Run: tidal auth login"
```

---

## Usage guide

### 1. Log in

```sh
tidal auth login      # opens the browser; authorize with your TIDAL account
tidal auth status     # shows user and country
tidal auth logout     # deletes the local tokens
```

### 2. Search

```sh
tidal search "aphex twin"                        # all types
tidal search "in rainbows" --type album --limit 5
tidal search "xtal" --type track --json          # JSON output (pipe-safe)
```

Types: `track`, `album`, `artist`, `playlist`, `all` (default). The IDs shown in the tables are what the other commands take.

### 3. Play in the terminal

```sh
tidal play "windowlicker"            # plays the top hit
tidal play --track 16025251          # by track ID
tidal play --album 61799588          # queues a whole album
tidal play --playlist <uuid>         # queues a playlist

tidal player status                  # ▶ 15 Step — Radiohead [0:42/3:57] (1/10 in queue)
tidal player pause | resume | toggle
tidal player next | prev
tidal player volume 60               # 0-100
tidal player queue                   # list the queue
tidal player queue add "xtal"        # append to the queue
tidal player stop                    # quits mpv and cleans up state
```

- The player **survives closing the terminal**; control it from any other one.
- Per-invocation quality: `--quality low|high|lossless|max` (default: `lossless` or your config value).
- Queues are capped at 100 tracks (TIDAL streaming URLs expire).

### 4. Playlists

```sh
tidal playlist list
tidal playlist show <uuid>
tidal playlist create "My list" --description "optional"
tidal playlist add <uuid> --track 16025251 --track 59962970
tidal playlist remove <uuid> --track 16025251
```

(The unofficial API cannot delete playlists; do that from the app.)

### 5. Favorites

```sh
tidal favorites tracks | albums | artists
tidal favorites add --track 16023303
tidal favorites add --album 61799588
tidal favorites remove --artist 16147
```

### 6. Control the desktop app

```sh
tidal app play-pause
tidal app next
tidal app prev
tidal app status        # Linux only (MPRIS)
```

- **macOS**: grant your terminal Accessibility permission (System Settings → Privacy & Security → Accessibility). Media keys go to the system's current "Now Playing" app — make sure that is TIDAL.
- **Linux**: requires a TIDAL app exposing MPRIS (tidal-hifi does).

### 7. Configuration (optional)

`config.json` in the config directory:

```json
{
  "quality": "lossless",
  "mpv_path": "/opt/homebrew/bin/mpv",
  "client_id": "...",
  "client_secret": "..."
}
```

Environment variables (take precedence over the file): `TIDAL_CLIENT_ID`, `TIDAL_CLIENT_SECRET`, `TIDAL_MPV_PATH`.

By default it uses the publicly known device-flow credentials from the ecosystem (the same ones python-tidal ships); you can replace them with your own.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | generic error |
| 2 | not logged in (`tidal auth login`) |
| 3 | no active player |
| 4 | mpv not installed |

With `--json`, data goes to stdout and diagnostics to stderr, so piping is safe: `tidal player status --json | jq .track.title`.

---

## Using with AI agents (Hermes / OpenClaw)

This repo ships an agent-facing skill file, [`SKILL.md`](SKILL.md), that teaches
SKILL.md-compatible agents how to drive the CLI: preflight checks, exit-code
protocol, JSON output contracts, recipes, and safety rules.

Prerequisite in both cases: the `tidal` binary must be on the agent's `PATH`
(`cargo install --path .`) and the account already logged in (`tidal auth login`
— the login is interactive, so do it yourself before handing the tool to an agent).

### Hermes Agent (Nous Research)

Hermes auto-discovers skills from `~/.hermes/skills/<name>/SKILL.md` on startup
and activates them based on the frontmatter `description`:

```sh
mkdir -p ~/.hermes/skills/tidal-cli
cp SKILL.md ~/.hermes/skills/tidal-cli/SKILL.md
# restart hermes; ask it e.g. "play some Aphex Twin on TIDAL"
```

### OpenClaw

OpenClaw loads skills from `~/.openclaw/skills/` (user-wide) or
`<workspace>/skills/` (per-project, highest precedence). The directory name
must match the frontmatter `name` (`tidal-cli`):

```sh
# user-wide
mkdir -p ~/.openclaw/skills/tidal-cli
cp SKILL.md ~/.openclaw/skills/tidal-cli/SKILL.md

# or per-workspace (committable to the repo)
mkdir -p <workspace>/skills/tidal-cli
cp SKILL.md <workspace>/skills/tidal-cli/SKILL.md
```

New sessions pick the skill up automatically; `openclaw skills` lists what was loaded.

Any other framework that accepts markdown context (AGENTS.md-style files, MCP
tool descriptions, system prompts) can reuse `SKILL.md` as-is — the body is
plain markdown with no OpenClaw/Hermes-specific syntax.

---

## Known limitations (v1)

- `tidal app status` is Linux-only; there is no desktop-app state readout on macOS/Windows.
- Queues > 100 tracks and very long sessions can hit expired URLs — relaunch with `tidal play` if that happens.
- "Max" (hi-res) quality availability depends on your subscription and the client credentials in use.
- The unofficial API can change without notice.
