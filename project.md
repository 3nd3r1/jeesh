# jeesh

A tmux-native console for viewing, prompting, and approving multiple running Claude Code and Antigravity CLI (`agy`) instances from one place without touching the existing tmux bar or nesting PTYs.

Named after Ender's squad of commanders directed from one console in Ender's Game.

## Why

Existing tools like `agent-deck` try to own tmux. They spawn their own sessions, overwrite global status options, break custom tmux bars and `tmux-continuum`, and fail to adopt panes that are already open. Running an interactive agent inside a nested PTY also breaks prefix keys, copy-paste, and resize.

`jeesh` stays a guest in the existing tmux server. It discovers panes already running across existing sessions (`dotfiles`, `keyboard`, `kubin`, etc.), shows their live state and output in one view, and sends prompts or approval keys back into them without forcing a pane jump.

## Constraints

- Reuse the existing tmux server and sessions. Never modify global `status-*` options or hooks that belong to the user's tmux config (`~/dotfiles/modules/home-manager/shells/lib/tmux/`).
- No PTY-in-PTY nesting. Interact with target panes via tmux commands (`capture-pane`, `load-buffer`/`paste-buffer`, `send-keys`, and optional `switch-client`).
- Support both `claude` (Claude Code) and `agy` (Antigravity CLI) from day one. Keep discovery extensible to `codex` and `opencode`.
- Package cleanly for NixOS / Home Manager (flake with a package output so it can be pulled into `~/dotfiles`).

## Verified local primitives

Everything below was checked directly on this machine (`bean`, NixOS, tmux 3.8, Claude Code 2.1.329, Antigravity CLI `agy`):

1. Pane discovery:
   `tmux list-panes -a -F '#{pane_id}|#{session_name}|#{window_index}|#{pane_current_command}|#{pane_current_path}|#{pane_title}|#{pane_pid}'`
   lists all running panes across all sessions. `pane_current_command` reports `claude`, `agy`, etc.

2. Claude Code session metadata:
   Each live Claude Code process writes `~/.claude/sessions/<pid>.json` with `pid`, `sessionId`, `cwd`, `name`, `startedAt`, and `tmux` (for example `"keyboard:@8.%10"`).
   Full structured transcripts and usage live at `~/.claude/projects/<encoded-cwd>/<sessionId>.jsonl`.

3. Live status via hooks:
   Both Claude Code and `agy` support lifecycle hooks (`UserPromptSubmit`, `PreToolUse`, `Notification`, `Stop`).
   Every tmux pane has `$TMUX_PANE` in its environment. A small hook subcommand (`jeesh hook <event>`) can write `{pane, agent, status, updated_at, message}` to `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` (`working`, `waiting`, `idle`). This avoids fragile terminal scraping.
   Stale state files are pruned when their `pane_id` no longer appears in `tmux list-panes -a`.

4. Live output preview:
   `tmux capture-pane -ep -t <pane_id>` returns the ANSI-colored current screen of a target pane.
   Polling every 250-500ms is enough for v1. Tmux control mode (`tmux -C`) `%output` events can replace polling later if needed.

5. Sending prompts and approvals without jumping:
   - Prompt text: load into a named tmux buffer (`tmux load-buffer -b jeesh -`), paste with bracketed paste (`tmux paste-buffer -p -b jeesh -t <pane_id>`), then `tmux send-keys -t <pane_id> Enter`. Bracketed paste preserves newlines and quotes.
   - Approvals and control keys: `tmux send-keys -t <pane_id> Enter` (accept), `Escape` (reject), `C-c` (interrupt), `Up`/`Down` (navigate multi-option prompts).
   - Escape hatch: `tmux switch-client -t <pane_id>` when the user actually wants to jump into the real pane for heavy interactive work.

## Planned architecture

Split into two clean layers so a TUI popup and a future desktop app share the same core:

1. Core engine (library or CLI backend):
   - Discovers live agent panes from tmux and enriches them with `~/.claude/sessions/*.json` and `$XDG_RUNTIME_DIR/jeesh/*.json`.
   - Captures pane output (`capture-pane -ep`).
   - Sends prompts (`paste-buffer -p` + `Enter`), approval keys (`send-keys`), and jump commands (`switch-client`).
   - Provides `jeesh hook <event>` for Claude Code and `agy` hooks, plus optional `notify-send` alerts when a background agent enters `waiting` or `idle`.
   - Can also expose JSON output (`jeesh list --json`, `jeesh capture <pane>`, `jeesh send <pane>`) for scripting or a future GUI frontend.

2. TUI frontend (v1 target):
   Designed to run inside `tmux display-popup -E -w 90% -h 85% jeesh` (bound to a prefix key like `C-a a`) or in a standalone terminal window.
   - Left pane: open agent instances grouped by tmux session/repo, sorted with `waiting` at the top, showing agent type (`claude`/`agy`), status badge, session/window name, and title.
   - Right pane: live ANSI preview of the selected agent's tmux pane.
   - Bottom input bar: prompt composer for sending messages directly to the selected pane.
   - Keybindings:
     - `j`/`k` or arrows: select agent
     - `i`: focus prompt input and send on Enter
     - `y` / `Enter`: send Enter (accept)
     - `n` / `Esc`: send Escape (reject)
     - `C-c`: send Ctrl-C to selected pane
     - `]` / `[`: jump selection to next/prev `waiting` agent
     - `Tab`: toggle full-width preview (helps when target pane is wider than the split)
     - `o`: jump to the real tmux pane (`switch-client`) and close popup
     - `N`: spawn a new `claude` or `agy` window in a chosen project session
     - `q`: close popup

3. Desktop app (later, optional):
   A Tauri or GTK frontend over the same core. Watches hook state and Claude JSONL transcripts via inotify, renders wide side-by-side pane previews or structured transcripts, sends prompts/approvals via the same backend, and can focus the kitty window via `hyprctl dispatch focuswindow` when jumping.

## Known caveats

- `capture-pane` renders at the target pane's real column width. If the preview pane in the TUI is narrower than the real tmux window, lines will wrap. The `Tab` full-width toggle or a wide popup mitigates this.
- `send-keys` and `capture-pane` handle monitoring, prompting, approving, and interrupting well, not interactive vim editing inside an agent. Keep the `o` jump hotkey for that remaining case.
- Verify `agy` hook payload format and event names (`https://antigravity.google/docs/hooks.md`) before wiring the `agy` hook adapter.

## Open decisions for the first implementation step

- Language: Go (Bubbletea + Lipgloss) or Rust (Ratatui). Both compile to a single static binary and package cleanly in Nix.
- Whether `jeesh` should auto-read Claude Code transcripts (`~/.claude/projects/*/*.jsonl`) in v1 for richer metadata (last user message, token count, model) or start with tmux + hook state only.
- Exact hook config snippet to add to `~/dotfiles/modules/home-manager/apps/claude-code.nix` and `antigravity-cli.nix`.
