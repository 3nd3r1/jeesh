---
id: TASK-42
title: Pin working agents above idle panes in Recent sidebar sort
status: To Do
assignee: []
created_date: '2026-12-03T11:28:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tui/state.rs
  - src/web/index.html
  - src/discovery.rs
priority: high
type: bug
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In both the TUI (`order_agents_recent` in `src/tui/state.rs`) and Web UI (`orderedAgents` in `src/web/index.html`), Recent mode sorts primarily by `last_activity_at` descending and only uses `status` as a tie-breaker when timestamps match to the exact second. Because `last_activity_at` uses `status_updated_at ?? started_at ?? window_activity`, a pane that stays `working` without emitting a fresh hook keeps its older `status_updated_at`, while any `idle` or `waiting` pane with a newer hook event jumps above it — causing actively working chats to sink to the bottom of the sidebar below idle panes.

Note: confirm bucket precedence before implementing — `working` first then `waiting`/`idle`/`unknown` by recency (matching the two-state `working` vs `ready` sidebar UX from TASK-24), or `waiting` -> `working` -> `idle`/`unknown` by recency.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `Recent` sort mode in both the TUI and Web UI prioritizes active `working` agents ahead of `idle` and `unknown` panes even when a working pane has an older `status_updated_at`, sorting by `last_activity_at` descending within each bucket
- [ ] #2 TUI (`order_agents_recent`) and Web UI (`orderedAgents`) apply the same status bucketing and deterministic tie-breaking rules
- [ ] #3 Project-grouped sort mode continues to behave without regression
- [ ] #4 Unit tests cover working panes with older timestamps sorting above newer idle panes, as well as recency ordering within each bucket
<!-- AC:END -->
