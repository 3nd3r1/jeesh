---
id: TASK-24
title: Simplify agent status UX to collapse waiting and idle into a clear ready state
status: To Do
assignee: []
created_date: '2026-12-01T09:01:00Z'
labels:
  - feature
  - tui
milestone: m-7
dependencies: []
priority: high
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Distinguishing `waiting` from `idle` in the sidebar creates confusion because `agy` only reports `working`/`idle` and Claude Code in auto mode rarely triggers distinct approval waits. Users primarily care whether an agent is actively working or ready for their input.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 TUI sidebar and preview header present a clear two-state model (`working` vs `ready`, plus dim dot for `unknown`) instead of separate `wait` and `idle` badges
- [ ] #2 Explicit hook messages (such as approval prompts) remain visible in the preview panel and notifications without cluttering the sidebar status
- [ ] #3 Tests and README are updated to reflect the simplified status display
<!-- AC:END -->
