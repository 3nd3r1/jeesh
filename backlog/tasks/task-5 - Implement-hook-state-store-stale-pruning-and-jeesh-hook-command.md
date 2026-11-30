---
id: TASK-5
title: Implement hook state store, stale pruning, and jeesh hook command
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:54:00Z'
updated_date: '2026-11-30T09:00:00Z'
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
- [x] #1 State store reads and atomically writes `{pane, agent, status, updated_at, message}` JSON files under `<state_dir>/<pane_id>.json` (defaulting to `$XDG_RUNTIME_DIR/jeesh`) and safely validates pane IDs before constructing file paths
- [x] #2 Stale state pruning removes `<pane_id>.json` files whose pane ID is not in the live tmux pane set while preserving active pane files and ignoring unrelated files
- [x] #3 Hook adapter normalizes both Claude Code events (`UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Notification`, `PermissionRequest`, `Stop`, `SessionStart`) and verified `agy` events (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `PostInvocation`, `Stop`) plus optional stdin JSON payloads (snake_case for Claude, camelCase for `agy`) into `working`/`waiting`/`idle` and optional message
- [x] #4 `jeesh hook <event> [--agent <name>] [--pane <pane_id>]` resolves pane ID (`--pane` or `$TMUX_PANE`), writes state, prints valid passive JSON (`{}`) on stdout for hook-contract compatibility, and exits 0 as a clean no-op when neither `--pane` nor `$TMUX_PANE` is set
- [x] #5 Unit tests cover Claude and `agy` event/payload normalization, atomic state read/write, stale pruning, and CLI smoke tests verify `jeesh hook` end-to-end
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create `src/state.rs` with `AgentStatus`, `HookState`, pane ID validation (`%<digits>`), atomic write (`<dir>/.<pane>.<pid>.tmp` -> `<dir>/<pane>.json`), resilient `read`/`read_all`, and `prune_stale` against a live pane ID set.
2. Create `src/hook.rs` normalizing Claude Code (`UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Notification`, `PermissionRequest`, `Stop`, `SessionStart`) and `agy` (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `PostInvocation`, `Stop`) events and optional stdin JSON payloads (snake_case + camelCase) into `HookState`.
3. Wire `jeesh hook` in `src/main.rs` (skipping stdin read when stdin is a terminal, emitting `{}` on stdout for hook-contract compatibility, and exiting 0 cleanly as a no-op when neither `--pane` nor `$TMUX_PANE` is set).
4. Add unit tests for Claude/`agy` normalization, atomic read/write, and stale pruning, plus end-to-end `jeesh hook` tests in `tests/cli_smoke.rs`.
5. Run `make fmt` and `make check` inside `nix-shell`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `src/state.rs` (atomic temp+rename write, `%<digits>` pane validation, `read`/`read_all`, and `prune_stale`), `src/hook.rs` (Claude snake_case + `agy` camelCase hook event/payload normalization), and wired `jeesh hook` in `src/main.rs` with passive `{}` stdout and safe non-tmux no-op. Verified with `nix-shell --run 'make fmt && make check'` (35/35 tests pass, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented hook state persistence, stale state pruning, and the `jeesh hook` command (`src/state.rs`, `src/hook.rs`, `src/main.rs`). Supports both Claude Code and verified `agy` lifecycle hooks and stdin payloads, writes `/run/user/1000/jeesh/<pane_id>.json` atomically, emits passive `{}` JSON on stdout, and exits 0 cleanly outside tmux. Verified with 35 passing unit and CLI smoke tests.
<!-- SECTION:FINAL_SUMMARY:END -->
