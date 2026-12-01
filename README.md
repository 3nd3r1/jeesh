<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo.png">
    <img src="docs/assets/logo.png" alt="jeesh" width="360">
  </picture>
</p>

<p align="center">A tmux-native console for viewing, prompting, approving, and spawning running Claude Code and Antigravity CLI (<code>agy</code>) instances from one popup.</p>

## Demo

![jeesh popup showing session-grouped agents sorted waiting first, live ANSI pane preview, full-width toggle, prompt composer, and spawn modal](docs/assets/demo.gif)

Run the self-contained demo on an isolated tmux socket without touching your live tmux sessions:

```sh
./demo/run.sh
```

The script builds `jeesh` if needed, starts three mock sessions (`api`, `web`, `infra`) with `claude` and `agy` panes, writes sample hook states, and tears everything down on exit.

## Install

### Let your coding agent set it up

Paste this into Claude Code or `agy` — it handles installing `jeesh`, wiring hooks (including Nix / Home Manager / dotfiles), and adding the tmux popup binding:

```text
Follow https://raw.githubusercontent.com/3nd3r1/jeesh/main/docs/agent-setup.md to install and configure jeesh on this machine.
```

### Manual install

Shell installer (Linux and macOS prebuilt binaries):

```sh
curl -fsSL https://raw.githubusercontent.com/3nd3r1/jeesh/main/install.sh | sh
jeesh init
```

From source with Cargo:

```sh
cargo install --git https://github.com/3nd3r1/jeesh
jeesh init
```

With Nix:

```sh
nix run github:3nd3r1/jeesh
```

Or add the flake as an input in NixOS / Home Manager and install `inputs.jeesh.packages.${pkgs.system}.default`.

## Usage

Open `jeesh` in a tmux popup over your existing server:

```tmux
bind a display-popup -E -w 90% -h 85% "jeesh"
```

`jeesh` stays a guest in tmux. It never spawns a competing tmux server, never nests PTYs, and never touches global `status-*` options or user tmux hooks.

CLI subcommands for scripts and hooks:

```sh
jeesh init                  # wire Claude Code and agy hooks + print tmux binding
jeesh web                   # start local browser console on http://127.0.0.1:7777
jeesh list                  # aligned table of live claude and agy panes
jeesh list --json           # machine-readable JSON snapshot
jeesh capture %37           # raw ANSI capture of a target pane
jeesh send %37 "run tests"  # bracketed-paste prompt + Enter
jeesh send %37 --key accept # send accept, reject, interrupt, or any tmux key
jeesh hook Stop             # record hook state for $TMUX_PANE (emits {})
```

## Keybindings

| Key | Action |
|---|---|
| `j` / `k` or arrows | Select agent |
| `]` / `[` | Jump to next or previous `ready` agent |
| `i` | Focus prompt bar (`Enter` sends, `Esc` cancels, `C-u` clears) |
| `y` / `Enter` | Send `Enter` (accept) to selected pane |
| `n` | Send `Escape` (reject) to selected pane |
| `C-x` | Send `C-c` (interrupt) to selected pane |
| `s` | Toggle sidebar sort (`recent` first / grouped by `project`) |
| `C-u` / `C-d` or `PgUp` / `PgDn` | Scroll preview up or down (`G` snaps back to live bottom) |
| `Tab` | Toggle full-width preview |
| `N` | Open spawn picker to start a `claude` or `agy` window in a tmux session |
| `o` | Jump to the real tmux pane (`switch-client`) and close popup |
| `Esc` / `q` / `C-c` | Close popup |

## Web UI

Run `jeesh web` to open a local browser dashboard backed by the same core engine (no Node or external runtime required):

```sh
jeesh web                           # listen on http://127.0.0.1:7777
jeesh web --port 8080               # custom port
jeesh web --host 0.0.0.0 --port 7777 # bind to all interfaces (e.g. Tailscale)
```

Features:
- Live SSE updates for agent status and ANSI-colored pane output.
- Toggle between `Recent` and `Project` sidebar ordering, and between `Focus` (single pane) and `Grid` (multi-pane) views.
- Send prompts, trigger `Accept` / `Reject` / `Stop`, and spawn new `claude` or `agy` windows in any tmux session.

> **Security note:** `jeesh web` has no built-in authentication and can send input to your live tmux panes. It defaults to `127.0.0.1` for safety — if you pass `--host 0.0.0.0` or a non-loopback address, restrict access with a firewall or private network (such as Tailscale).

## Configuration

`jeesh` is zero-config by default. To customize defaults, create `~/.config/jeesh/config.toml` (all keys are optional):

```toml
sort = "recent"      # "recent" (default) or "project"
preview_lines = 500  # scrollback lines captured for preview scrolling
notify = false       # enable desktop notifications for jeesh hook by default
```

## Status hooks

Run `jeesh init` to merge hooks into `~/.claude/settings.json` and `~/.gemini/config/hooks.json` automatically (use `jeesh init --dry-run` to preview; read-only Nix / Home Manager symlinks are detected safely).

Without hooks configured, every pane still shows up with live output preview, prompting, approvals, and jumping, while its status badge stays a dim dot (`unknown`).

Hook state is stored at `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` and pruned automatically when a pane exits. Pass `--notify` or set `JEESH_NOTIFY=1` to send desktop alerts via `notify-send` when a background pane transitions to `waiting` or `idle`. Running `jeesh hook` outside tmux is a no-op that prints `{}` and exits `0`.

Claude Code (`~/.claude/settings.json`):

```json
{
  "hooks": {
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "jeesh hook UserPromptSubmit" }] }],
    "PreToolUse": [{ "hooks": [{ "type": "command", "command": "jeesh hook PreToolUse" }] }],
    "Notification": [{ "hooks": [{ "type": "command", "command": "jeesh hook Notification --notify" }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "jeesh hook Stop --notify" }] }]
  }
}
```

Antigravity CLI (`~/.gemini/config/hooks.json`):

```json
{
  "jeesh": {
    "SessionStart": [{ "type": "command", "command": "jeesh hook SessionStart --agent agy" }],
    "PreInvocation": [{ "type": "command", "command": "jeesh hook PreInvocation --agent agy" }],
    "PostToolUse": [
      {
        "matcher": "*",
        "hooks": [{ "type": "command", "command": "jeesh hook PostToolUse --agent agy" }]
      }
    ],
    "Stop": [{ "type": "command", "command": "jeesh hook Stop --agent agy --notify" }]
  }
}
```

## What works

- Discovery of live `claude` and `agy` panes across all tmux sessions via `tmux list-panes -a`.
- Claude session name enrichment from `~/.claude/sessions/*.json` matched by tmux pane ID with PID fallback.
- Live status badges (`working` / `ready`, plus dim dot for `unknown`) from Claude Code and `agy` hooks, with explicit hook messages shown in the preview panel, stale file pruning, and optional desktop notifications for background panes.
- Live ANSI preview via `tmux capture-pane -ep` polled every 300ms, anchored to recent bottom output, with `Tab` full-width mode.
- Prompt delivery via named tmux buffer (`jeesh`) with bracketed paste (`paste-buffer -d -p`) and `Enter`, approval and interrupt keys via `send-keys`, pane spawning via `new-window`, and escape-hatch jump via `switch-client`.

## Caveats

- `capture-pane` renders at the target pane's actual column width. Long lines wrap when the split preview is narrower than the real window. Press `Tab` for full width or `o` to jump into the pane.
- `agy` currently exposes `SessionStart`, `PreInvocation`, `PostToolUse`, and `Stop` hooks (no separate `Notification` hook), so `agy` panes report `working` and `idle` rather than `waiting`.
- `send-keys` handles prompts, approvals, and interrupts, not interactive editor sessions inside an agent. Use `o` for heavy interactive work.

## Development

```sh
nix-shell --run "make check"   # rustfmt, clippy, unit and isolated tmux tests
nix flake check                # full sandboxed Nix build and test suite
nix-shell --run "backlog board"
```

## License

MIT
