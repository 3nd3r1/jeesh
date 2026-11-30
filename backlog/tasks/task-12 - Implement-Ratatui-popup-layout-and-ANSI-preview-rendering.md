---
id: TASK-12
title: Implement Ratatui popup layout and ANSI preview rendering
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T13:32:00Z'
updated_date: '2026-11-30T13:47:00Z'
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
- [x] #1 Left pane renders session-grouped agents with agent type (`claude`/`agy`), status badge (`waiting`/`working`/`idle`/`unknown`), session/window target, display name, and highlight on the selected row, plus a clear empty state when no agents are running
- [x] #2 Right pane renders live ANSI-colored `capture-pane -ep` output for the selected agent, preserving terminal colors/styles and keeping recent bottom output visible when the captured pane is taller than the preview viewport
- [x] #3 Full-width preview mode (`Tab`) hides the left agent list so wide target panes render with maximum horizontal room
- [x] #4 Bottom prompt composer bar visually distinguishes normal vs focused prompt input mode (showing typed text and cursor when active), paired with a concise keybinding and status/error feedback line
- [x] #5 Deterministic Ratatui `TestBackend` tests verify split layout rendering, session grouping and status badges, ANSI styling preservation, `Tab` full-width toggle, prompt focus state, and empty-agent rendering
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create src/tui/ui.rs and export it from src/tui/mod.rs.
2. Implement render(frame, state) with vertical layout (main split, 3-line prompt composer bar, 1-line footer), hiding the left list when state.full_width_preview() is true.
3. Render left session-grouped agent list with agent kind, status badge (waiting/working/idle/unknown), window target, display name, selection highlight via ListState, and clean empty state.
4. Render right live ANSI preview via ansi_to_tui (with raw fallback), trimming trailing blank capture lines and bottom-anchoring scroll offset so recent output remains visible even when taller than the viewport, plus header metadata and optional hook message.
5. Render bottom prompt composer (normal vs focused styling + terminal cursor placement) and status/keybinding footer.
6. Add deterministic Ratatui TestBackend tests covering split layout, session grouping/badges, ANSI styling preservation, Tab full-width toggle, prompt focus mode, bottom-anchored preview scrolling, and empty state, then run make fmt && make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented Ratatui popup layout and ANSI preview rendering in src/tui/ui.rs with ansi-to-tui SGR parsing, trailing blank capture trimming, bottom-anchored scroll offset calculation, Tab full-width preview toggle, focused prompt composer bar with cursor placement, and keybinding/status/error footer. Verified with make fmt && make check (66/66 tests including 5 TestBackend UI tests, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented the Ratatui popup layout and live ANSI preview renderer in src/tui/ui.rs (session-grouped left list with status badges and empty state, bottom-anchored ANSI preview pane, Tab full-width toggle, focused prompt bar with cursor, and status/error footer). Verified with 5 deterministic Ratatui TestBackend tests (66/66 total tests passing, clippy clean).
<!-- SECTION:FINAL_SUMMARY:END -->
