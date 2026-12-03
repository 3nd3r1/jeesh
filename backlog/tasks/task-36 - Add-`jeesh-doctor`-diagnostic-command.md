---
id: TASK-36
title: Add `jeesh doctor` diagnostic command
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
labels: []
milestone: m-10
dependencies: []
priority: medium
type: feature
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When hooks or notifications are not firing, users currently have to inspect tmux, JSON config files, and runtime state manually. Add a `jeesh doctor` command to check setup health in one pass.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh doctor` checks tmux connectivity, Claude Code and `agy` hook wiring, runtime state directory, and `notify-send` availability
- [ ] #2 Output clearly distinguishes passing checks from actionable warnings or errors
<!-- AC:END -->
