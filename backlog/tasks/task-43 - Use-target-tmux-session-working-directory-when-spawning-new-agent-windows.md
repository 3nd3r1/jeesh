---
id: TASK-43
title: Use target tmux session working directory when spawning new agent windows
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T11:28:00Z'
updated_date: '2026-12-04T12:51:00Z'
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
- [x] #1 Spawning a new agent window in a target tmux session passes `-c <path>` resolved from the target session's directory (`#{session_path}` or an existing pane cwd in that session) instead of inheriting the invoking `jeesh` process cwd
- [x] #2 Both TUI (`N` spawn picker) and Web UI spawn flows launch the new pane in the target session's directory even when `jeesh` is invoked from a different directory
- [x] #3 If no valid target session directory is available, spawning degrades gracefully without failing
- [x] #4 Unit tests cover `-c <path>` argument construction and isolated tmux integration tests verify the spawned pane starts in the target session's directory rather than the caller's cwd
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update TmuxClient::new_window_args in src/tmux.rs to accept an optional cwd and pass -c <path> when non-empty.
2. Add pure session directory selection helper and TmuxClient::resolve_session_dir that prefers the target session's #{session_path} when it exists on disk, falls back to an existing pane's #{pane_current_path} in that session (preferring most recently active), and returns None if no valid directory exists.
3. Update TmuxClient::spawn_window (and add spawn_window_in) so both TUI and Web UI spawn flows automatically pass the resolved target session directory via -c and degrade gracefully when unavailable.
4. Add unit tests for new_window_args (-c handling) and directory resolution fallbacks, plus isolated tmux integration tests covering TmuxClient::spawn_window, TUI spawn picker (src/tui/app.rs), and Web UI POST /api/spawn (tests/web_api.rs) verifying the spawned pane starts in the target session's directory rather than the caller's cwd.
5. Run nix-shell --run 'make check' to verify formatting, clippy, and all tests.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated TmuxClient::new_window_args to accept an optional cwd and pass -c <path>, added TmuxClient::resolve_session_dir (preferring existing #{session_path} and falling back to the most recently active live pane's #{pane_current_path} in that session), and wired TmuxClient::spawn_window to resolve the target session directory so both TUI (N picker) and Web UI (POST /api/spawn) launch new agent panes in the target session's directory and degrade gracefully when no valid directory exists. Added unit tests for -c argument construction and directory fallback logic plus isolated tmux tests for core spawn, TUI spawn picker, and Web UI spawn. Verified with nix-shell --run 'make check' (all checks and tests pass).
<!-- SECTION:FINAL_SUMMARY:END -->
