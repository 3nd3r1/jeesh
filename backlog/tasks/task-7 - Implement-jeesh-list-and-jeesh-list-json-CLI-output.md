---
id: TASK-7
title: Implement jeesh list and jeesh list --json CLI output
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:54:00Z'
updated_date: '2026-11-30T09:05:00Z'
labels:
  - rust
  - cli
  - tmux
milestone: m-1
dependencies:
  - TASK-6
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scripts, debugging workflows, and a future desktop frontend need direct CLI access to the enriched list of live agents discovered across tmux sessions without opening the interactive TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `jeesh list --json` prints a valid JSON array of enriched `AgentInstance` objects (or `[]` when no agent panes or tmux server are active) and exits 0
- [x] #2 `jeesh list` prints a concise human-readable summary showing status, agent kind, pane ID, session/window, and display name/title (or a clear empty message when no agents are running)
- [x] #3 Running `jeesh list` prunes stale hook state files under the runtime state directory
- [x] #4 Integration tests against the isolated tmux harness with temporary state and Claude session directories verify both `jeesh list --json` and human-readable output end-to-end
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Wire `Command::List { json }` in `src/main.rs` using `jeesh::discovery::discover_default_agents()`, emitting pretty JSON (`[]` when empty) for `--json` and a concise column-aligned table (or empty notice) for human-readable output, with unit tests for table formatting.
2. Update `tests/cli_smoke.rs` so `stubs_parse_and_report_unimplemented` reflects only the remaining stub commands (`Tui`, `capture`, `send`).
3. Add end-to-end integration tests in `tests/cli_list.rs` driving the real `jeesh` binary against `TestTmux` (`JEESH_TMUX_SOCKET`, `TMUX_TMPDIR`, `XDG_RUNTIME_DIR`, `JEESH_CLAUDE_SESSIONS_DIR`) covering `list --json`, human-readable `list`, stale hook state pruning, and no-server empty output.
4. Verify inside `nix-shell` (`make fmt && make check`) and with `nix flake check`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Wired `jeesh list` and `jeesh list --json` in `src/main.rs` with column-aligned human table formatting and pretty JSON output, added end-to-end isolated tmux integration tests in `tests/cli_list.rs`, and caught/fixed a tmux `LC_ALL=C` delimiter sanitization bug via `nix flake check`. Verified with `LC_ALL=C make fmt && LC_ALL=C make check` (43/43 tests pass) and `nix flake check`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented `jeesh list` (aligned table or empty notice) and `jeesh list --json` (pretty JSON array) backed by unified agent discovery and stale hook state pruning (`src/main.rs`, `tests/cli_list.rs`). Verified end-to-end against isolated tmux sockets, under `LC_ALL=C`, against the live ambient server (read-only), and via `nix flake check` (43/43 tests pass).
<!-- SECTION:FINAL_SUMMARY:END -->
