---
id: TASK-32
title: Add sidebar search and filter in TUI and Web UI
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
labels: []
milestone: m-8
dependencies: []
priority: medium
type: feature
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With many agent panes running across sessions, stepping through the list with `j`/`k` is slow. Add quick filtering by project, agent type, status, or title.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pressing `/` in the TUI (and using a filter box in Web UI) narrows the visible agent list live
- [ ] #2 Clearing the filter restores the full list and preserves selection cleanly
<!-- AC:END -->
