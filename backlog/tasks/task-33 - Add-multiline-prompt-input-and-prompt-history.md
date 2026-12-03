---
id: TASK-33
title: Add multiline prompt input and prompt history
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tui/state.rs
  - src/tui/ui.rs
  - src/tui/app.rs
  - src/web/index.html
priority: medium
type: enhancement
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The backend sends prompts with bracketed paste (`paste-buffer -p`), which preserves newlines, and the Web UI already supports multiline authoring (`Shift+Enter` in `<textarea>`), but the TUI prompt bar is single-line with no history. Add TUI multiline authoring and in-session recall of recent prompts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Users can author multiline prompts in the TUI (inline newline insertion or `$EDITOR`) and send them intact via bracketed paste
- [ ] #2 Users can cycle through recent prompts in the TUI prompt bar (Up/Down) without losing an unsent draft
- [ ] #3 Unit tests cover multiline prompt editing/cursor movement and prompt history recall
<!-- AC:END -->
