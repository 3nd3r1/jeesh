---
id: TASK-11
title: Add Ratatui dependencies and pure TUI state model
status: To Do
assignee: []
created_date: '2026-11-30T13:32:00Z'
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
- [ ] #1 `Cargo.toml` and `Cargo.lock` add `ratatui` and `crossterm` (plus a minimal ANSI-to-Ratatui parser if needed), keeping `make check` and `nix flake check` passing
- [ ] #2 TUI state groups live `AgentInstance` items by tmux session, sorting sessions with `waiting` agents to the top and ordering agents `waiting` -> `working` -> `idle` -> `unknown` within each session while preserving the selected `pane_id` across refreshes when panes reorder or exit
- [ ] #3 Pure key-to-action handling supports normal-mode navigation (`j`/`k`/`Up`/`Down`), next/prev `waiting` jump (`]`/`[`), approval/control actions (`y`/`Enter` accept, `n`/`Esc` reject, `C-c` interrupt), full-width preview toggle (`Tab`), pane jump (`o`), quit (`q`), and prompt input mode (`i` focus, text editing/backspace, `Enter` submit non-empty prompt and return to normal mode, `Esc` cancel)
- [ ] #4 Unit tests cover session grouping and `waiting`-first ordering, selection stability across refreshes, `]`/`[` wrap-around navigation, prompt editing/submission, and normal/input key transitions without requiring a TTY
<!-- AC:END -->
