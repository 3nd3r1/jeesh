---
id: TASK-4
title: Implement tmux pane discovery and agent classification
status: To Do
assignee: []
created_date: '2026-11-30T08:54:00Z'
labels:
  - rust
  - tmux
  - core
milestone: m-1
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh needs to discover already-running Claude Code and Antigravity CLI panes across all sessions in the existing tmux server without touching global tmux options or spawning a competing server. A clean core tmux discovery module will feed both the CLI list command and the future TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Core module defines `AgentKind` (`claude`, `agy`, extensible to future agents like `codex` and `opencode`) and `PaneInfo` (`pane_id`, `session_name`, `window_index`, `window_name`, `command`, `cwd`, `title`, `pid`, `agent`) with JSON serialization
- [ ] #2 Tmux client runs `tmux list-panes -a -F ...` using a safe field separator that handles `|` and spaces in titles/paths, supports targeting an explicit socket for isolated tests while defaulting to the ambient server, and treats "no server running" as an empty pane list
- [ ] #3 Unit tests cover tmux command construction, pane output parsing (including special characters and empty fields), and agent classification (`claude`, `agy`, and ignoring non-agent panes)
- [ ] #4 Isolated tmux integration test verifies discovering panes across multiple sessions and windows without touching the live user tmux server
<!-- AC:END -->
