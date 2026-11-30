---
id: TASK-17
title: Add optional notify-send alerts on waiting and idle hook transitions
status: To Do
assignee: []
created_date: '2026-11-30T14:09:00Z'
labels:
  - rust
  - hooks
  - cli
milestone: m-4
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When an agent running in a background tmux pane finishes or blocks on approval, users benefit from an optional desktop alert without repeatedly opening jeesh to poll.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh hook` supports opt-in desktop notifications (via `--notify` flag or `JEESH_NOTIFY=1`, disabled by default) triggered only when a pane transitions into `waiting` or `idle` (suppressing duplicate alerts when the prior recorded status was already the same)
- [ ] #2 Notifications are suppressed when the target pane is currently the active pane of an attached tmux client so alerts fire only for background agents, and missing tmux or `notify-send` degrades silently so `jeesh hook` still writes state, emits `{}`, and exits `0`
- [ ] #3 Notification title and body clearly identify the agent (`claude`/`agy`), status (`waiting`/`idle`), target session/window when resolvable, and hook message if present
- [ ] #4 Unit tests verify transition deduplication, opt-in gating, active-pane suppression, and `notify-send` command construction, plus CLI integration tests with a fake `notify-send` script verify invocation and graceful fallback when unavailable
<!-- AC:END -->
