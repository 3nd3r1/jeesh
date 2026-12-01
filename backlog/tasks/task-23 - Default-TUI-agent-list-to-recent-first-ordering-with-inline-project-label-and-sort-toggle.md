---
id: TASK-23
title: >-
  Default TUI agent list to recent-first ordering with inline project label and
  sort toggle
status: To Do
assignee: []
created_date: '2026-12-01T09:01:00Z'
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
- [ ] #1 Default TUI list shows a flat recent-first ordering based on latest activity (`status_updated_at` and tmux window activity fallback)
- [ ] #2 Each row in recent-first mode displays the tmux session/project name inline alongside agent and window info
- [ ] #3 Pressing `s` toggles between `recent` and `project` grouped views without losing the currently selected pane
- [ ] #4 Unit tests cover recent-first sorting, fallback ordering when timestamps are absent, and toggling sort modes
<!-- AC:END -->
