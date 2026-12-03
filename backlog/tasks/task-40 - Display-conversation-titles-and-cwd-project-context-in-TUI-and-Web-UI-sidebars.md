---
id: TASK-40
title: Display conversation titles and cwd project context in TUI and Web UI sidebars
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T11:26:00Z'
updated_date: '2026-12-03T13:40:00Z'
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
- [x] #1 Web UI sidebar rows show `display_title` and relative time on line 1, and `<project> · <agent>` (or the waiting approval message when status is waiting; git branch is added in TASK-35) on line 2, with no `session:window` coordinates in sidebar rows
- [x] #2 TUI sidebar rows lead with `display_title` and dim `<project>` metadata (omitting `session:window`), while the preview title bar and prompt bar keep `session:window` for tmux jump context
- [x] #3 Project sort mode in both TUI and Web UI groups panes by `cwd`-derived `project` name instead of `tmux_session`
- [x] #4 TUI render tests cover the title-first sidebar layout in both `recent` and `project` sort modes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update group_and_order_agents in src/tui/state.rs to group by cwd-derived agent.project (falling back to tmux_session when empty) instead of tmux_session.
2. Update TUI sidebar rendering in src/tui/ui.rs so rows lead with display_title and dim project metadata (in Recent mode, when project differs from display_title; in Project mode, grouped under project header) with no session:window in sidebar rows, while keeping session:window in the preview title bar and prompt bar.
3. Update Web UI in src/web/index.html: group Project sort mode by agent.project (fallback tmux_session), render display_title + relative time on line 1, and <project> · <agent> (or waiting approval message when status is waiting) on line 2 with no session:window in sidebar rows, while keeping session:window in topbar.
4. Update and add TUI render tests in src/tui/ui.rs and state tests in src/tui/state.rs covering title-first layout in both recent and project modes and cwd-based project grouping. Run make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated TUI sidebar (src/tui/ui.rs) and Web UI sidebar (src/web/index.html) to lead with display_title and cwd-derived project context while keeping session:window in preview/topbar/prompt chrome. Updated Project sort mode in both frontends to group by cwd-derived project. Verified with make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated TUI and Web UI sidebars to lead with resolved display_title and cwd-derived project context without session:window clutter, while retaining session:window in the TUI preview/prompt bars and Web topbar. Updated Project sort mode in both frontends to group by cwd-derived project instead of tmux_session. Added TUI state and render test coverage and verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
