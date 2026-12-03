---
id: TASK-40
title: Display conversation titles and cwd project context in TUI and Web UI sidebars
status: To Do
assignee: []
created_date: '2026-12-03T11:26:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-9
dependencies:
  - TASK-39
references:
  - src/tui/state.rs
  - src/tui/ui.rs
  - src/web/index.html
priority: high
type: enhancement
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The TUI and Web UI sidebars currently lead with tmux coordinates (like jeesh:5) and group by tmux_session, which adds no task context and mislabels panes whose cwd is in a different repository. Once discovery exposes resolved display_title and cwd-based project names (TASK-39), the sidebars should lead with conversation titles and real project context while keeping session:window only in the preview header and Web topbar.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Web UI sidebar rows show `display_title` and relative time on line 1, and `<project> · <agent>` (or the waiting approval message when status is waiting; git branch is added in TASK-35) on line 2, with no `session:window` coordinates in sidebar rows
- [ ] #2 TUI sidebar rows lead with `display_title` and dim `<project>` metadata (omitting `session:window`), while the preview title bar and prompt bar keep `session:window` for tmux jump context
- [ ] #3 Project sort mode in both TUI and Web UI groups panes by `cwd`-derived `project` name instead of `tmux_session`
- [ ] #4 TUI render tests cover the title-first sidebar layout in both `recent` and `project` sort modes
<!-- AC:END -->
