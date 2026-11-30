---
id: TASK-5
title: Implement hook state store, stale pruning, and jeesh hook command
status: To Do
assignee: []
created_date: '2026-11-30T08:54:00Z'
labels:
  - rust
  - hooks
  - cli
milestone: m-1
dependencies:
  - TASK-4
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scraping terminal output for agent status is fragile. Both Claude Code and Antigravity CLI (`agy`) support lifecycle hooks running inside tmux panes with `$TMUX_PANE` set. Persisting normalized status (`working`, `waiting`, `idle`) under `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` and pruning stale files gives reliable live state without interfering with agent execution.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 State store reads and atomically writes `{pane, agent, status, updated_at, message}` JSON files under `<state_dir>/<pane_id>.json` (defaulting to `$XDG_RUNTIME_DIR/jeesh`) and safely validates pane IDs before constructing file paths
- [ ] #2 Stale state pruning removes `<pane_id>.json` files whose pane ID is not in the live tmux pane set while preserving active pane files and ignoring unrelated files
- [ ] #3 Hook adapter normalizes both Claude Code events (`UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Notification`, `PermissionRequest`, `Stop`, `SessionStart`) and verified `agy` events (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `PostInvocation`, `Stop`) plus optional stdin JSON payloads (snake_case for Claude, camelCase for `agy`) into `working`/`waiting`/`idle` and optional message
- [ ] #4 `jeesh hook <event> [--agent <name>] [--pane <pane_id>]` resolves pane ID (`--pane` or `$TMUX_PANE`), writes state, prints valid passive JSON (`{}`) on stdout for hook-contract compatibility, and exits 0 as a clean no-op when neither `--pane` nor `$TMUX_PANE` is set
- [ ] #5 Unit tests cover Claude and `agy` event/payload normalization, atomic state read/write, stale pruning, and CLI smoke tests verify `jeesh hook` end-to-end
<!-- AC:END -->
