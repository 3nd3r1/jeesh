---
id: TASK-23
title: >-
  Default TUI agent list to recent-first ordering with inline project label and
  sort toggle
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T09:01:00Z'
updated_date: '2026-12-01T09:38:00Z'
labels:
  - feature
  - tui
milestone: m-7
dependencies: []
priority: high
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Grouping chats strictly by project buries recently active conversations across repos. Users want a ChatGPT-style recent-first list by default with the project name visible inline, while still being able to switch to project-grouped view when needed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Default TUI list shows a flat recent-first ordering based on latest activity (`status_updated_at` and tmux window activity fallback)
- [x] #2 Each row in recent-first mode displays the tmux session/project name inline alongside agent and window info
- [x] #3 Pressing `s` toggles between `recent` and `project` grouped views without losing the currently selected pane
- [x] #4 Unit tests cover recent-first sorting, fallback ordering when timestamps are absent, and toggling sort modes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add #{window_activity} to LIST_PANES_FORMAT in src/tmux.rs, PaneInfo in src/agent.rs, and AgentInstance in src/discovery.rs with a normalized last_activity_at() helper.
2. Add SortMode (Recent default, Project) to AppState in src/tui/state.rs, flat recent-first ordering, and 's' keybinding to toggle sort mode while preserving selected pane_id.
3. Update src/tui/ui.rs to show inline session:window in Recent mode, sort mode indicator in the sidebar title, and 's' in footer hints.
4. Add unit tests for parsing window_activity, recent-first sorting with fallbacks, and toggling sort modes; update README keybindings.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Defaulted the TUI sidebar to flat recent-first ordering using hook status_updated_at, tmux #{window_activity}, and Claude started_at (normalized to Unix seconds). Added inline session:window labels in recent mode, a sort-mode indicator in the sidebar header, and 's' keybinding to toggle between recent and project-grouped views without losing the selected pane. Verified with cargo fmt, clippy, and all 88 unit and isolated tmux integration tests via make check.
<!-- SECTION:FINAL_SUMMARY:END -->
