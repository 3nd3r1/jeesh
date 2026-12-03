---
id: TASK-29
title: Support preview scrolling on Claude Code alternate-screen panes
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-03T07:57:00Z'
labels: []
milestone: m-8
dependencies: []
priority: high
type: bug
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Claude Code runs in tmux alternate screen mode (`alternate_on=1`, `history_size=0`), so `capture-pane -S -N` only returns the visible viewport and `jeesh` preview scrolling (`C-u`/`C-d`/`PgUp`/`PgDn`) cannot scroll up. Scrolling should work on Claude panes as well as normal-screen panes like `agy`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Users can scroll up and down through earlier output on live Claude Code panes from the TUI preview
- [x] #2 Normal-screen pane scrolling (`agy`) continues to work without regression
- [x] #3 Tests cover the alternate-screen scrolling behavior
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Expose tmux `#{alternate_on}` as `alternate_screen: bool` on `PaneInfo` and `AgentInstance` (updating `LIST_PANES_FORMAT` and `parse_pane_line`).
2. Add `ControlKey::PageUp` (`PPage`), `ControlKey::PageDown` (`NPage`), and `ControlKey::ScrollBottom` (`C-End`) with aliases in `src/tmux.rs`.
3. In `AppState::handle_normal_key`, when the selected agent has `alternate_screen == true`, dispatch `SendControlKey` (`PageUp`/`PageDown`/`ScrollBottom`) for `PgUp`/`C-u`, `PgDn`/`C-d`, and `G` instead of local scrollback offsetting; keep normal-screen local scrolling unchanged.
4. In `TuiController::handle_key`, send scroll control keys quietly and immediately refresh the preview.
5. Add unit tests for `parse_pane_line`, `ControlKey`, and TUI alternate-screen vs normal-screen scrolling, then run `make check`.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added `alternate_screen` detection (`#{alternate_on}` in `tmux list-panes -a`) to `PaneInfo` and `AgentInstance`, added `ControlKey::PageUp` (`PPage`), `ControlKey::PageDown` (`NPage`), and `ControlKey::ScrollBottom` (`C-End`), and updated the TUI to forward `C-u`/`PgUp`, `C-d`/`PgDn`, and `G` to alternate-screen panes silently with immediate preview refresh while preserving local scrollback scrolling for normal-screen panes. Verified with `nix-shell --run "make check"` (all 104 tests pass) and live `jeesh list --json` showing `alternate_screen: true` for Claude Code and `false` for `agy`.
<!-- SECTION:FINAL_SUMMARY:END -->
