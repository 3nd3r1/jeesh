---
id: TASK-30
title: Add kill/close agent pane action in TUI, Web UI, and CLI
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tmux.rs
  - src/cli.rs
  - src/tui/state.rs
  - src/tui/app.rs
  - src/tui/ui.rs
  - src/web/mod.rs
  - src/web/index.html
priority: high
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users can spawn new agent windows from `jeesh` but currently have to jump out to tmux to close finished ones. Add a confirmed close/kill pane action across the core engine, TUI, Web UI, and `jeesh kill <pane>` CLI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Core engine exposes a validated pane close/kill operation and `jeesh kill <pane>` works from the CLI
- [ ] #2 TUI and Web UI allow closing the selected agent pane with confirmation
- [ ] #3 Stale hook state is cleaned up after closing a pane and tests cover the flow
<!-- AC:END -->
