---
id: TASK-16
title: Add N spawn picker modal to the TUI
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T14:09:00Z'
updated_date: '2026-11-30T14:17:00Z'
labels:
  - rust
  - tui
milestone: m-4
dependencies:
  - TASK-15
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users want to spin up a new claude or agy window inside any existing project tmux session directly from the jeesh popup without dropping back to a shell.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pressing `N` in normal mode fetches existing tmux sessions and opens a lightweight spawn overlay modal pre-selecting the current agent session (or surfacing a clear notice if no tmux sessions exist)
- [x] #2 The modal supports choosing the target session (`j`/`k`/`Up`/`Down`), toggling agent type `claude` vs `agy` (`Tab`/`h`/`l`/`Left`/`Right`), confirming with `Enter`, and canceling with `Esc`/`q`
- [x] #3 Confirming spawns the chosen agent window via `TmuxClient::spawn_agent_window`, immediately refreshes the agent list, selects the newly spawned pane when discovered, and surfaces tmux errors in the status bar without crashing
- [x] #4 Unit tests, Ratatui `TestBackend` modal rendering tests, and an isolated tmux controller test verify modal state transitions, rendering, cancellation, and spawning
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend src/tui/state.rs with InputMode::Spawn, SpawnPickerState, pending_select_pane tracking on refresh, AppAction::OpenSpawnPicker / SpawnAgent, N hotkey in normal mode, and modal key handling (j/k/Up/Down, Tab/h/l/Left/Right, Enter, Esc/q).
2. Add centered Ratatui Clear + overlay spawn modal rendering in src/tui/ui.rs showing agent selector (claude/agy) and session list with theme-safe reversed selection, plus updated footer hints.
3. Wire OpenSpawnPicker (TmuxClient::list_sessions) and SpawnAgent (TmuxClient::spawn_agent_window + pending pane selection + immediate refresh + error notice) in src/tui/app.rs.
4. Add state unit tests, TestBackend modal rendering tests, and an isolated tmux TuiController test verifying N opens the picker, spawns a window into the chosen session, and selects it upon discovery, then run make fmt && make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added InputMode::Spawn, SpawnPickerState, pending_select_pane refresh selection, and N modal key handling in src/tui/state.rs; centered Ratatui Clear overlay modal and updated footer hints in src/tui/ui.rs; TmuxClient::list_sessions and spawn_agent_window controller dispatch in src/tui/app.rs. Verified with make fmt && make check (76/76 tests including state, TestBackend modal, and isolated tmux controller tests, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented the N spawn picker modal in the TUI (src/tui/state.rs, src/tui/ui.rs, src/tui/app.rs): fetches existing tmux sessions, pre-selects the current agent session, lets users choose session and claude/agy, spawns via TmuxClient::spawn_agent_window, and selects the new pane upon discovery. Verified with 76/76 passing tests and clippy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
