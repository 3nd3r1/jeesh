---
id: TASK-8
title: Implement core tmux pane capture and jeesh capture CLI
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T12:54:00Z'
updated_date: '2026-11-30T12:55:00Z'
labels:
  - rust
  - tmux
  - cli
milestone: m-2
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both the upcoming TUI live preview pane and CLI/scripting workflows need to inspect the live ANSI-colored screen of any tmux pane without nesting PTYs or attaching to the pane.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `TmuxClient` provides `capture_pane_args(pane_id)` and `capture_pane(pane_id)` validating `pane_id` and running `tmux capture-pane -ep -t <pane_id>`, returning captured ANSI output verbatim and clear errors for invalid or missing panes
- [x] #2 `jeesh capture <pane>` prints the captured ANSI output to stdout verbatim and exits non-zero with a clear error message if the pane is invalid or does not exist
- [x] #3 Unit tests verify `capture-pane` argument construction (ambient and isolated socket) and pane ID validation
- [x] #4 Isolated tmux integration tests verify capturing ANSI-colored pane output through both `TmuxClient::capture_pane` and the `jeesh capture <pane>` binary, plus missing-pane error handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `capture_pane_args(pane_id)` and `capture_pane(pane_id)` to `TmuxClient` in `src/tmux.rs`, validating `pane_id` with `validate_pane_id` and running `tmux capture-pane -ep -t <pane_id>`.
2. Wire `Command::Capture { pane }` in `src/main.rs` to print captured ANSI output verbatim (`print!`, not adding extra blank lines) and update `tests/cli_smoke.rs`.
3. Add unit tests for `capture-pane` argument construction and pane ID validation, plus isolated tmux integration tests in `tests/tmux_capture.rs` testing ANSI color preservation via both library and `jeesh capture` CLI plus missing pane error handling.
4. Verify with `nix-shell --run "make fmt && make check"`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `TmuxClient::capture_pane_args` and `TmuxClient::capture_pane` (`capture-pane -ep -t <pane_id>`), wired `jeesh capture <pane>` in `src/main.rs`, and added unit + isolated tmux integration tests in `tests/tmux_capture.rs`. Verified with `nix-shell --run 'make fmt && make check'` (46/46 tests pass, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented core ANSI pane capture (`TmuxClient::capture_pane` via `tmux capture-pane -ep -t <pane_id>`) and the `jeesh capture <pane>` CLI command. Verified ANSI escape preservation and missing/invalid pane error handling via unit tests and isolated tmux integration tests (`tests/tmux_capture.rs`, 46/46 passing).
<!-- SECTION:FINAL_SUMMARY:END -->
