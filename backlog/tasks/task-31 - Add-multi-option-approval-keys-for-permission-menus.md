---
id: TASK-31
title: Add multi-option approval keys for permission menus
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-10T12:54:00Z'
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
- [x] #1 TUI Normal mode lets users send numbered option selections and menu up/down navigation keys to the selected pane without clobbering `j`/`k`/arrow sidebar navigation
- [x] #2 Web UI exposes numbered option triggers alongside the existing `↑`/`↓` arrow buttons
- [x] #3 Existing accept/reject/interrupt shortcuts remain intact and unit tests cover the new key dispatch behavior
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add ControlKey::Choice(u8) (1-9) and digit alias support in src/tmux.rs.
2. Add TUI Normal mode bindings in src/tui/state.rs for numbered option picks (1-9) and menu up/down navigation (K/J, C-p/C-n, Shift+Up/Down) without clobbering j/k/arrow sidebar navigation, and surface concise hints in src/tui/ui.rs.
3. Add numbered option buttons (1-4) alongside the existing up/down buttons in src/web/index.html.
4. Update README.md keybindings table and add unit + integration tests covering tmux key resolution, TUI dispatch, and Web UI key triggers.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added multi-option permission menu controls across core, TUI, and Web UI:
- Core (src/tmux.rs): added ControlKey::Choice(u8) (1-9), choice/from_digit constructors, and digit alias support in ControlKey::from_alias.
- TUI (src/tui/state.rs, src/tui/ui.rs): added Normal mode bindings for numbered picks (1-9) and menu navigation (J/K, C-n/C-p, Shift+Up/Down) without affecting j/k/arrow sidebar navigation, plus 1-9/J/K footer hints.
- Web UI (src/web/index.html): added compact 1-4 option buttons alongside the existing up/down buttons with a divider and responsive wrapping.
- Docs & Tests: updated README.md keybindings table and added unit and integration tests (make check passes; inline Web JS verified with node --check).
<!-- SECTION:FINAL_SUMMARY:END -->
