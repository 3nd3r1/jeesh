---
id: TASK-31
title: Add multi-option approval keys for permission menus
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tmux.rs
  - src/tui/state.rs
  - src/tui/ui.rs
  - src/web/index.html
priority: medium
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Claude Code and `agy` frequently present multi-option permission menus (for example numbered choices or arrow-navigated lists) where binary accept/reject keys are insufficient. `ControlKey::Up`/`Down` and Web UI arrow buttons already exist (`src/web/index.html`), but TUI Normal mode currently lacks non-conflicting menu navigation keys and neither UI supports quick numbered choice selection without jumping into the pane.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 TUI Normal mode lets users send numbered option selections and menu up/down navigation keys to the selected pane without clobbering `j`/`k`/arrow sidebar navigation
- [ ] #2 Web UI exposes numbered option triggers alongside the existing `↑`/`↓` arrow buttons
- [ ] #3 Existing accept/reject/interrupt shortcuts remain intact and unit tests cover the new key dispatch behavior
<!-- AC:END -->
