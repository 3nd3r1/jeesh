---
id: TASK-43
title: Use target tmux session working directory when spawning new agent windows
status: To Do
assignee: []
created_date: '2026-12-03T11:28:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tmux.rs
  - src/tui/app.rs
  - src/web/mod.rs
priority: high
type: bug
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When spawning a new agent window (such as pressing `N` in the TUI and selecting a target tmux session like `jeesh`), `TmuxClient::new_window_args` runs `tmux new-window -d -t <session> -P -F #{pane_id} <command>` without `-c <path>`. Without `-c`, tmux inherits the working directory of the process invoking `jeesh` (wherever the popup or client was opened from) instead of the target session's directory (`#{session_path}` or an existing pane's cwd in that session).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spawning a new agent window in a target tmux session passes `-c <path>` resolved from the target session's directory (`#{session_path}` or an existing pane cwd in that session) instead of inheriting the invoking `jeesh` process cwd
- [ ] #2 Both TUI (`N` spawn picker) and Web UI spawn flows launch the new pane in the target session's directory even when `jeesh` is invoked from a different directory
- [ ] #3 If no valid target session directory is available, spawning degrades gracefully without failing
- [ ] #4 Unit tests cover `-c <path>` argument construction and isolated tmux integration tests verify the spawned pane starts in the target session's directory rather than the caller's cwd
<!-- AC:END -->
