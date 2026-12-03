---
id: TASK-42
title: Pin working agents above idle panes in Recent sidebar sort
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T11:28:00Z'
updated_date: '2026-12-03T13:31:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tui/state.rs
  - src/web/index.html
  - src/discovery.rs
priority: high
type: bug
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In both the TUI (`order_agents_recent` in `src/tui/state.rs`) and Web UI (`orderedAgents` in `src/web/index.html`), Recent mode sorts primarily by `last_activity_at` descending and only uses `status` as a tie-breaker when timestamps match to the exact second. Because `last_activity_at` uses `status_updated_at ?? started_at ?? window_activity`, a pane that stays `working` without emitting a fresh hook keeps its older `status_updated_at`, while any `idle` or `waiting` pane with a newer hook event jumps above it — causing actively working chats to sink to the bottom of the sidebar below idle panes.

Note: confirm bucket precedence before implementing — `working` first then `waiting`/`idle`/`unknown` by recency (matching the two-state `working` vs `ready` sidebar UX from TASK-24), or `waiting` -> `working` -> `idle`/`unknown` by recency.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `Recent` sort mode in both the TUI and Web UI prioritizes active `working` agents ahead of `idle` and `unknown` panes even when a working pane has an older `status_updated_at`, sorting by `last_activity_at` descending within each bucket
- [x] #2 TUI (`order_agents_recent`) and Web UI (`orderedAgents`) apply the same status bucketing and deterministic tie-breaking rules
- [x] #3 Project-grouped sort mode continues to behave without regression
- [x] #4 Unit tests cover working panes with older timestamps sorting above newer idle panes, as well as recency ordering within each bucket
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a recent_status_bucket helper in src/tui/state.rs (working -> 0, waiting/idle/unknown -> 1) and sort order_agents_recent by bucket ascending, last_activity_at descending, then existing deterministic tie-breakers (status, tmux_session, window_index, pane_numeric_id, pane_id).
2. Apply the matching recentBucket(status) bucketing and tie-breaking in orderedAgents() in src/web/index.html.
3. Add unit tests in src/tui/state.rs covering older working panes sorting above newer idle/waiting/unknown panes, recency ordering within each bucket, and unchanged project-grouped sort behavior.
4. Run make check and verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed bucket precedence with user: working first, then waiting/idle/unknown by recency. Updated order_agents_recent (TUI) and orderedAgents (Web UI) with matching bucketing and tie-breakers. Verified with make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned working agents above ready/unknown panes in Recent sort mode across both TUI (src/tui/state.rs) and Web UI (src/web/index.html) while preserving recency descending within each bucket and unchanged Project sort behavior. Added unit test coverage and verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
