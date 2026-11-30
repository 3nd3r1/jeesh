---
id: TASK-12
title: Implement Ratatui popup layout and ANSI preview rendering
status: To Do
assignee: []
created_date: '2026-11-30T13:32:00Z'
labels:
  - rust
  - tui
milestone: m-3
dependencies:
  - TASK-11
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users open jeesh inside a tmux display-popup to scan all active Claude Code and agy agents at a glance, inspect live ANSI terminal output from the selected pane without wrapping pain, and compose prompts without switching panes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Left pane renders session-grouped agents with agent type (`claude`/`agy`), status badge (`waiting`/`working`/`idle`/`unknown`), session/window target, display name, and highlight on the selected row, plus a clear empty state when no agents are running
- [ ] #2 Right pane renders live ANSI-colored `capture-pane -ep` output for the selected agent, preserving terminal colors/styles and keeping recent bottom output visible when the captured pane is taller than the preview viewport
- [ ] #3 Full-width preview mode (`Tab`) hides the left agent list so wide target panes render with maximum horizontal room
- [ ] #4 Bottom prompt composer bar visually distinguishes normal vs focused prompt input mode (showing typed text and cursor when active), paired with a concise keybinding and status/error feedback line
- [ ] #5 Deterministic Ratatui `TestBackend` tests verify split layout rendering, session grouping and status badges, ANSI styling preservation, `Tab` full-width toggle, prompt focus state, and empty-agent rendering
<!-- AC:END -->
