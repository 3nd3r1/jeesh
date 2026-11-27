---
id: doc-1
title: Direction
type: other
created_date: '2026-11-27T13:50:00Z'
updated_date: '2026-11-27T13:51:00Z'
---
Owned by the user. Agents read it and do not edit it.

## Goal

Build a tmux-native console for viewing, prompting, and approving running Claude Code and Antigravity CLI (`agy`) instances from one place. Stay a guest in the existing tmux server: never nest PTYs and never touch global tmux status options or user hooks.

Keep it small and readable. Split a clean core engine from the TUI popup so CLI scripting and a future desktop frontend can share the same backend.

## Where we are (2026-11-27)

Repo skeleton only. `project.md`, `README.md`, `AGENTS.md`, `shell.nix`, and Backlog.md are set up. No application code exists yet.

## Open direction calls

Record these with `backlog decision create` before writing code in `m-0`:

1. Language: Go (Bubbletea + Lipgloss) or Rust (Ratatui). `shell.nix` currently carries Go tooling copied from `miro`.
2. Claude transcripts in v1: read `~/.claude/projects/*/*.jsonl` in v1 for richer metadata (last user message, model, token count) or start with tmux + `~/.claude/sessions/*.json` + hook state only.
3. Hook config snippets for `~/dotfiles/modules/home-manager/apps/claude-code.nix` and `antigravity-cli.nix` (after verifying `agy` hook payload format and event names).

## Milestones, in order

1. Skeleton (`m-0`): record stack and v1 scope decisions, set up Nix flake and package build, stub CLI binary, and isolated tmux test harness.
2. Discovery and hooks (`m-1`): discover live `claude` and `agy` panes across tmux sessions, enrich with Claude session metadata and hook state in `$XDG_RUNTIME_DIR/jeesh/`, prune stale state, and add `jeesh hook` and `jeesh list --json`.
3. Capture and send (`m-2`): capture ANSI pane previews (`capture-pane -ep`), send prompts via named tmux buffer and bracketed paste, send approval and interrupt keys, support `switch-client` jump, and expose `jeesh capture` and `jeesh send`.
4. TUI console (`m-3`): interactive popup TUI with session-grouped agent list sorted `waiting` first, live ANSI preview pane, `Tab` full-width toggle, prompt bar, approval hotkeys, and jump escape hatch.
5. Spawn and alerts (`m-4`): spawn new `claude` or `agy` windows in a chosen tmux session (`N`) and send optional `notify-send` alerts when background agents enter `waiting` or `idle`.
6. Dotfiles integration and docs (`m-5`): NixOS / Home Manager flake integration, verified Claude Code and `agy` hook configs, `tmux display-popup` keybinding, and quickstart/caveats docs.

## Parked

Do not build these unless asked:

- Desktop app (Tauri or GTK over the same core, with `hyprctl` window focusing).
- Tmux control mode (`tmux -C`) `%output` streaming instead of 250-500ms polling.
- Full adapters for `codex` and `opencode` (keep discovery extensible, build adapters later).
