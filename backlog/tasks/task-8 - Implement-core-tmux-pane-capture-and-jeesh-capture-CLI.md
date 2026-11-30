---
id: TASK-8
title: Implement core tmux pane capture and jeesh capture CLI
status: To Do
assignee: []
created_date: '2026-11-30T12:54:00Z'
labels:
  - rust
  - tmux
  - cli
milestone: m-2
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both the upcoming TUI live preview pane and CLI/scripting workflows need to inspect the live ANSI-colored screen of any tmux pane without nesting PTYs or attaching to the pane.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `TmuxClient` provides `capture_pane_args(pane_id)` and `capture_pane(pane_id)` validating `pane_id` and running `tmux capture-pane -ep -t <pane_id>`, returning captured ANSI output verbatim and clear errors for invalid or missing panes
- [ ] #2 `jeesh capture <pane>` prints the captured ANSI output to stdout verbatim and exits non-zero with a clear error message if the pane is invalid or does not exist
- [ ] #3 Unit tests verify `capture-pane` argument construction (ambient and isolated socket) and pane ID validation
- [ ] #4 Isolated tmux integration tests verify capturing ANSI-colored pane output through both `TmuxClient::capture_pane` and the `jeesh capture <pane>` binary, plus missing-pane error handling
<!-- AC:END -->
