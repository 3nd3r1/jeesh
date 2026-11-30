---
id: TASK-14
title: Fix TUI list formatting clutter and ANSI/selection color issues
status: To Do
assignee: []
created_date: '2026-11-30T14:08:00Z'
labels:
  - rust
  - tui
milestone: m-4
dependencies: []
references:
  - project.md
priority: high
type: bug
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live usage inside tmux display-popup surfaced visual clutter in the agent list and prompt bar (raw %pane IDs like %7, noisy unknown badges when hooks are not yet configured, duplicated session and agent names like jeesh:4 agy under jeesh) plus color/contrast glitches (DarkGray text on DarkGray selection background and ANSI SGR preview rendering quirks).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Left agent list omits redundant session prefixes and duplicate agent/title labels, replaces noisy `unknown` text with a clean subtle status indicator while keeping clear `waiting`/`working`/`idle` badges, and shows human-readable agent labels instead of raw `%id` in the prompt bar and notices
- [ ] #2 Selected-row highlighting maintains readable contrast across all status, agent, and text spans with no same-color fg/bg clashes
- [ ] #3 ANSI preview parsing and rendering cleanly handle real `claude` and `agy` `capture-pane -ep` SGR sequences (including combined codes like `0;2;3`, `39` default foreground reset, 256-color, dim, and italic) without leaking styles across spans or lines
- [ ] #4 Ratatui `TestBackend` tests verify cleaned-up list formatting, readable selection contrast, and real-world `claude`/`agy` ANSI SGR sequences
<!-- AC:END -->
