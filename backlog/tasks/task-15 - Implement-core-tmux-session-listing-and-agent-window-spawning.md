---
id: TASK-15
title: Implement core tmux session listing and agent window spawning
status: To Do
assignee: []
created_date: '2026-11-30T14:08:00Z'
labels:
  - rust
  - tmux
milestone: m-4
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
To let users spawn new claude or agy instances inside an existing project session from jeesh without touching global tmux config or spawning a competing server, the core tmux client needs session discovery and new-window execution.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `TmuxClient::list_sessions()` returns existing tmux sessions (name and path) sorted deterministically, returning an empty list cleanly when no tmux server is running
- [ ] #2 `TmuxClient::spawn_agent_window(session, agent)` validates the session name and runs `tmux new-window -d -t <session> -P -F #{pane_id} <agent>` (or an explicit command helper for tests), returning the new validated `%pane_id`
- [ ] #3 Unit tests verify `list-sessions` output parsing, `new-window` argument construction (ambient and isolated socket), and invalid session name rejection
- [ ] #4 Isolated `TestTmux` integration tests verify listing sessions and spawning a new window in a target session, confirming the returned `%pane_id` appears in `list-panes`
<!-- AC:END -->
