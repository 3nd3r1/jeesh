---
id: TASK-11
title: Add Ratatui dependencies and pure TUI state model
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T13:32:00Z'
updated_date: '2026-11-30T13:45:00Z'
labels:
  - rust
  - tui
milestone: m-3
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The interactive popup TUI needs deterministic session-grouped agent ordering, selection tracking across live refreshes, prompt editing, and keybinding dispatch kept decoupled from terminal I/O so behavior stays small, readable, and unit-testable without a TTY.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `Cargo.toml` and `Cargo.lock` add `ratatui` and `crossterm` (plus a minimal ANSI-to-Ratatui parser if needed), keeping `make check` and `nix flake check` passing
- [x] #2 TUI state groups live `AgentInstance` items by tmux session, sorting sessions with `waiting` agents to the top and ordering agents `waiting` -> `working` -> `idle` -> `unknown` within each session while preserving the selected `pane_id` across refreshes when panes reorder or exit
- [x] #3 Pure key-to-action handling supports normal-mode navigation (`j`/`k`/`Up`/`Down`), next/prev `waiting` jump (`]`/`[`), approval/control actions (`y`/`Enter` accept, `n`/`Esc` reject, `C-c` interrupt), full-width preview toggle (`Tab`), pane jump (`o`), quit (`q`), and prompt input mode (`i` focus, text editing/backspace, `Enter` submit non-empty prompt and return to normal mode, `Esc` cancel)
- [x] #4 Unit tests cover session grouping and `waiting`-first ordering, selection stability across refreshes, `]`/`[` wrap-around navigation, prompt editing/submission, and normal/input key transitions without requiring a TTY
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add ratatui, crossterm, and ansi-to-tui to Cargo.toml with matching crossterm feature versions (verify single crossterm/ratatui-core in cargo tree) and update Cargo.lock.
2. Create src/tui/mod.rs and src/tui/state.rs (wired under src/main.rs so jeesh lib remains free of TUI dependencies) implementing session-grouped waiting-first ordering, ListRow derivation, selection stability across refreshes, InputMode/prompt editing, and pure handle_key_event -> AppAction transitions.
3. Add comprehensive unit tests in src/tui/state.rs covering session grouping, waiting-first sorting, selection preservation/clamping on refresh, ]/[ waiting wrap-around navigation, prompt editing/submission/cancel, and all normal/input key transitions.
4. Verify with nix-shell --run 'make fmt && make check' and nix flake check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added ratatui 0.30, crossterm 0.29, and ansi-to-tui 9 to Cargo.toml/Cargo.lock (sharing a single crossterm 0.29 and ratatui-core 0.1.2). Implemented pure TUI state model in src/tui/state.rs under the binary crate so jeesh lib stays free of TUI dependencies. Verified with make fmt && make check (61/61 tests, clippy clean) and nix flake check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Ratatui/crossterm/ansi-to-tui dependencies and implemented the terminal-independent TUI state model in src/tui/state.rs (session-grouped waiting-first agent ordering, pane_id selection stability across refreshes, UTF-8 prompt editing, and pure normal/prompt key-to-action dispatch). Verified with 61/61 tests (7 new state unit tests), clippy clean, and nix flake check.
<!-- SECTION:FINAL_SUMMARY:END -->
