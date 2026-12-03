---
id: TASK-41
title: Add manual pane rename override in TUI and Web UI
status: To Do
assignee: []
created_date: '2026-12-03T11:26:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-9
dependencies:
  - TASK-39
  - TASK-40
references:
  - src/state.rs
  - src/discovery.rs
  - src/tui/state.rs
  - src/web/mod.rs
  - src/web/index.html
priority: low
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Automatic conversation titles cover most threads, but users occasionally want to pin a custom label (for example pr-review or thesis-plots) that never gets overwritten by hooks or agent title updates. Storing an optional override in hook state provides a lightweight escape hatch across both frontends.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `HookState` supports an optional `custom_name` field that takes highest priority in `display_title` and is preserved when subsequent hooks update status or message
- [ ] #2 Users can set or clear a pane custom name from the TUI (`r` keybind) and Web UI (inline/click edit), with clearing reverting to automatic naming
- [ ] #3 Unit tests verify `custom_name` priority, preservation across hook writes, and reverting to automatic titles when cleared
<!-- AC:END -->
