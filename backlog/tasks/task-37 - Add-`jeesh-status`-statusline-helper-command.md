---
id: TASK-37
title: Add `jeesh status` statusline helper command
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
updated_date: '2026-12-03T12:24:00Z'
labels: []
milestone: m-10
dependencies: []
references:
  - src/cli.rs
  - src/discovery.rs
priority: low
type: feature
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users may want to display a compact agent summary (for example `2 ready · 1 working`) in their own tmux status bar or desktop bar without `jeesh` modifying global tmux options.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh status` prints a fast, single-line summary of live agent counts suitable for status bars
- [ ] #2 Command exits cleanly with empty or zero output when no agents are running or no tmux server is active
- [ ] #3 Unit tests cover status formatting across empty, working, and ready agent snapshots
<!-- AC:END -->
