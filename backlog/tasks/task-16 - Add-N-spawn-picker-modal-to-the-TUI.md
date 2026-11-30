---
id: TASK-16
title: Add N spawn picker modal to the TUI
status: To Do
assignee: []
created_date: '2026-11-30T14:09:00Z'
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
- [ ] #1 Pressing `N` in normal mode fetches existing tmux sessions and opens a lightweight spawn overlay modal pre-selecting the current agent session (or surfacing a clear notice if no tmux sessions exist)
- [ ] #2 The modal supports choosing the target session (`j`/`k`/`Up`/`Down`), toggling agent type `claude` vs `agy` (`Tab`/`h`/`l`/`Left`/`Right`), confirming with `Enter`, and canceling with `Esc`/`q`
- [ ] #3 Confirming spawns the chosen agent window via `TmuxClient::spawn_agent_window`, immediately refreshes the agent list, selects the newly spawned pane when discovered, and surfaces tmux errors in the status bar without crashing
- [ ] #4 Unit tests, Ratatui `TestBackend` modal rendering tests, and an isolated tmux controller test verify modal state transitions, rendering, cancellation, and spawning
<!-- AC:END -->
