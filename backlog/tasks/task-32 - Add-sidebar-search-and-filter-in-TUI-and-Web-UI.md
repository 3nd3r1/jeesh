---
id: TASK-32
title: Add sidebar search and filter in TUI and Web UI
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-9
dependencies:
  - TASK-40
references:
  - src/tui/state.rs
  - src/tui/ui.rs
  - src/web/index.html
priority: medium
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With many agent panes running across sessions, stepping through the list with `j`/`k` is slow. Add quick filtering by project, agent type, status, or title.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pressing `/` in the TUI (and using a filter box in Web UI) narrows the visible agent list live by `display_title`, `project`, `tmux_session`, `agent`, or `status`
- [ ] #2 Clearing the filter (`Esc` or empty query) restores the full list and preserves selection cleanly
- [ ] #3 Unit tests cover TUI filter matching, empty-match handling, navigation, and clearing
<!-- AC:END -->
