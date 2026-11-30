---
id: TASK-14
title: Fix TUI list formatting clutter and ANSI/selection color issues
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T14:08:00Z'
updated_date: '2026-11-30T14:13:00Z'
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
- [x] #1 Left agent list omits redundant session prefixes and duplicate agent/title labels, replaces noisy `unknown` text with a clean subtle status indicator while keeping clear `waiting`/`working`/`idle` badges, and shows human-readable agent labels instead of raw `%id` in the prompt bar and notices
- [x] #2 Selected-row highlighting maintains readable contrast across all status, agent, and text spans with no same-color fg/bg clashes
- [x] #3 ANSI preview parsing and rendering cleanly handle real `claude` and `agy` `capture-pane -ep` SGR sequences (including combined codes like `0;2;3`, `39` default foreground reset, 256-color, dim, and italic) without leaking styles across spans or lines
- [x] #4 Ratatui `TestBackend` tests verify cleaned-up list formatting, readable selection contrast, and real-world `claude`/`agy` ANSI SGR sequences
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add human-readable label helpers for AgentInstance in src/tui/ui.rs and src/tui/app.rs (short target session:window, deduplicated name when title matches agent kind, compact status badges: ● wait / ◐ work / ○ idle / subtle · for unknown) so raw %pane IDs, repeated session names, duplicate agy labels, and noisy unknown text are removed from the list, preview title, prompt bar, and notices.
2. Replace the clashing DarkGray-on-DarkGray List highlight_style with per-row selection styling (▸ prefix + uniform Modifier::REVERSED | Modifier::BOLD) and theme-adaptive colors (default fg + Cyan/Yellow/Green/Magenta/LightBlue accents, no DarkGray-on-DarkGray or hardcoded White).
3. Harden parse_preview_text in src/tui/ui.rs to normalize colon-separated SGR truecolor/256-color sequences if present, apply explicit Color::Reset base style on the preview Paragraph so styles never bleed from borders, and preserve real claude/agy SGR codes (0;2;3, 39, 256-color, dim, italic).
4. Update and add TestBackend UI tests covering deduplicated list formatting, human-readable prompt/notice labels, selection highlight contrast, and real claude/agy ANSI SGR captures, then verify with make fmt && make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed raw %pane IDs, repeated session prefixes, duplicate agent/title labels, and noisy unknown text across src/tui/ui.rs and src/tui/app.rs. Replaced DarkGray-on-DarkGray List highlight with uniform REVERSED|BOLD per-row selection and theme-adaptive colors. Added colon-separated SGR normalization and explicit Color::Reset base styling on the preview Paragraph. Verified with make fmt && make check (69/69 tests, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed TUI list clutter (removed raw %pane IDs, duplicate session/agent names, and noisy unknown labels), eliminated DarkGray-on-DarkGray selection contrast clashes with uniform reversed highlighting, and hardened ANSI SGR parsing (colon truecolor/256-color normalization and explicit Color::Reset preview styling). Verified with 69/69 tests passing and clippy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
