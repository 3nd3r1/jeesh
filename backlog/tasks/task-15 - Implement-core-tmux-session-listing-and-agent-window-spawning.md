---
id: TASK-15
title: Implement core tmux session listing and agent window spawning
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T14:08:00Z'
updated_date: '2026-11-30T14:14:00Z'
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
- [x] #1 `TmuxClient::list_sessions()` returns existing tmux sessions (name and path) sorted deterministically, returning an empty list cleanly when no tmux server is running
- [x] #2 `TmuxClient::spawn_agent_window(session, agent)` validates the session name and runs `tmux new-window -d -t <session> -P -F #{pane_id} <agent>` (or an explicit command helper for tests), returning the new validated `%pane_id`
- [x] #3 Unit tests verify `list-sessions` output parsing, `new-window` argument construction (ambient and isolated socket), and invalid session name rejection
- [x] #4 Isolated `TestTmux` integration tests verify listing sessions and spawning a new window in a target session, confirming the returned `%pane_id` appears in `list-panes`
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add SessionInfo, LIST_SESSIONS_FORMAT, validate_session_name, parse_list_sessions_output, TmuxClient::list_sessions_args/list_sessions, and TmuxClient::new_window_args/spawn_window/spawn_agent_window in src/tmux.rs.
2. Add unit tests in src/tmux.rs verifying list-sessions parsing, deterministic sorting, new-window arg construction (ambient and isolated socket), and invalid session name rejection.
3. Add isolated tmux integration tests in tests/tmux_spawn.rs verifying list_sessions (including no-server empty return) and spawning a new window in a chosen session with the returned %pane_id appearing in list_panes.
4. Verify with nix-shell --run 'make fmt && make check'.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added SessionInfo, LIST_SESSIONS_FORMAT, validate_session_name, parse_list_sessions_output, TmuxClient::list_sessions_args/list_sessions, and TmuxClient::new_window_args/spawn_window/spawn_agent_window in src/tmux.rs, plus unit tests and isolated TestTmux integration tests in tests/tmux_spawn.rs. Verified with make fmt && make check (73/73 tests, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented core tmux session listing (TmuxClient::list_sessions, sorted deterministically with graceful no-server handling) and agent window spawning (TmuxClient::spawn_agent_window via tmux new-window -d -t <session> -P -F #{pane_id} <agent>) in src/tmux.rs, with unit tests and isolated TestTmux integration tests (tests/tmux_spawn.rs; 73/73 passing).
<!-- SECTION:FINAL_SUMMARY:END -->
