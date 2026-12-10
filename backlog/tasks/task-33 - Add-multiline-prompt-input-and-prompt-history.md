---
id: TASK-33
title: Add multiline prompt input and prompt history
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-10T13:13:00Z'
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
- [x] #1 Users can author multiline prompts in the TUI (inline newline insertion or `$EDITOR`) and send them intact via bracketed paste
- [x] #2 Users can cycle through recent prompts in the TUI prompt bar (Up/Down) without losing an unsent draft
- [x] #3 Unit tests cover multiline prompt editing/cursor movement and prompt history recall
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add multiline prompt editing (Shift+Enter, Alt+Enter, Ctrl+j newline insertion; line-aware Home/End/C-a/C-e and Up/Down cursor movement) and in-session prompt history recall with unsent draft preservation in src/tui/state.rs.
2. Update src/tui/ui.rs to dynamically size the prompt bar (1-5 visible lines with vertical scroll), render continuation line markers, position the cursor accurately on multiline prompts, and update PROMPT_HINTS.
3. Update README.md keybindings documentation.
4. Add unit tests for multiline editing, cursor movement, history recall with draft preservation, and multiline prompt rendering, then run make check.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added multiline prompt editing and in-session prompt history to the TUI:
- State (src/tui/state.rs): added inline newline insertion (Shift+Enter, Alt+Enter, Ctrl+j), line-aware Home/End/Ctrl+a/Ctrl+e and Up/Down cursor movement with UTF-8 column clamping, and bounded in-session prompt history (Up/Down at top/bottom line or Ctrl+p/Ctrl+n) that preserves unsent drafts and deduplicates consecutive identical prompts.
- UI (src/tui/ui.rs): dynamically expands the focused prompt box (1-5 visible lines with vertical scrolling), renders continuation line markers, positions the 2D terminal cursor accurately, and updates PROMPT_HINTS.
- Docs & Tests: updated README.md and added unit tests covering multiline editing, cursor movement, history recall with draft preservation, and multiline prompt rendering (make check passes).
<!-- SECTION:FINAL_SUMMARY:END -->
