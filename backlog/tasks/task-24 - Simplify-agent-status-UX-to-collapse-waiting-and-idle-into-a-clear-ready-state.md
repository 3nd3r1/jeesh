---
id: TASK-24
title: Simplify agent status UX to collapse waiting and idle into a clear ready state
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T09:01:00Z'
updated_date: '2026-12-01T09:40:00Z'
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
- [x] #1 TUI sidebar and preview header present a clear two-state model (`working` vs `ready`, plus dim dot for `unknown`) instead of separate `wait` and `idle` badges
- [x] #2 Explicit hook messages (such as approval prompts) remain visible in the preview panel and notifications without cluttering the sidebar status
- [x] #3 Tests and README are updated to reflect the simplified status display
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Collapse Waiting and Idle into a unified 'ready' UX state in src/tui/state.rs (ready_count, ListRow::SessionHeader.ready, jump_ready on ]/[) while keeping core AgentStatus intact for hooks/JSON/notifications.
2. Update src/tui/ui.rs status_indicator, sidebar title, session headers, and preview header to show 'working' (cyan) vs 'ready' (green) plus dim dot for 'unknown', keeping explicit hook messages in the preview bottom border.
3. Update TUI unit tests and README.md to reflect the simplified working/ready status model.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Collapsed Waiting and Idle into a unified 'ready' UX state across the TUI sidebar, session headers, preview header, and ]/[ jump navigation, while preserving explicit hook messages in the preview panel bottom border and keeping core AgentStatus intact for hooks/JSON/notifications. Updated unit tests and README. Verified via make check (88 tests, 0 clippy warnings).
<!-- SECTION:FINAL_SUMMARY:END -->
