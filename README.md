# jeesh

A tmux-native console for viewing, prompting, and approving running Claude Code and Antigravity CLI (`agy`) instances from one place.

Status: skeleton only. No application code exists yet. The design notes and open decisions live in [project.md](project.md) and [backlog/docs/doc-1 - Direction.md](backlog/docs/doc-1%20-%20Direction.md).

## How it will work

`jeesh` stays a guest in the existing tmux server. It never spawns a separate server, never nests PTYs, and never changes global `status-*` options or user tmux hooks.

It discovers live `claude` and `agy` panes across all open tmux sessions via `tmux list-panes -a`, enriches them with `~/.claude/sessions/*.json` and hook state in `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json`, and previews their screen with `tmux capture-pane -ep`. Prompts go back through a named tmux buffer with bracketed paste (`paste-buffer -p`) and `Enter`, while approvals and interrupts use `tmux send-keys`.

## Planned TUI flow

Run inside `tmux display-popup -E -w 90% -h 85% jeesh` or a standalone terminal:

1. Left pane lists live agents grouped by tmux session, with `waiting` agents sorted to the top.
2. Right pane shows the live ANSI screen of the selected pane, with `Tab` to toggle full-width preview.
3. Bottom bar sends prompts with `i`, while `y`/`n`/`C-c` send approvals or interrupts and `]`/`[` step through waiting agents.
4. `o` jumps straight to the real tmux pane with `switch-client` and closes the popup.

## Development

```sh
nix-shell
backlog board
```

## License

MIT
