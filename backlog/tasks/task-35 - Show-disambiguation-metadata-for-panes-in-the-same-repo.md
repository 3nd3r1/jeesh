---
id: TASK-35
title: Show disambiguation metadata for panes in the same repo
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
labels: []
milestone: m-9
dependencies: []
priority: medium
type: enhancement
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Running multiple panes in the same repository makes them hard to tell apart in the sidebar. Surface lightweight context such as git branch (from `pane_current_path`) and optional Claude transcript summary (last prompt or model).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Agent discovery surfaces git branch when `pane_current_path` is inside a git repo
- [ ] #2 Sidebar and `jeesh list --json` expose the extra metadata without slowing down polling
<!-- AC:END -->
