---
id: TASK-25
title: Add optional ~/.config/jeesh/config.toml for user preferences
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T09:01:00Z'
updated_date: '2026-12-01T09:42:00Z'
labels:
  - feature
  - config
milestone: m-7
dependencies:
  - TASK-23
priority: medium
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users should be able to persist personal preferences such as default sort mode (`recent` vs `project`), preview scrollback length, and notification defaults without flags or code changes, while keeping `jeesh` zero-config when no file exists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Missing `~/.config/jeesh/config.toml` falls back cleanly to built-in defaults with no error
- [x] #2 Supported settings include default sort mode (`recent` | `project`), `preview_lines`, and default `notify` behavior
- [x] #3 Invalid config files produce a clear error or warning without crashing agent hooks
- [x] #4 Unit tests cover default loading, partial configs, and invalid config handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create src/config.rs (exported from src/lib.rs) with Config { sort, preview_lines, notify }, default_config_path() honoring JEESH_CONFIG and XDG_CONFIG_HOME, zero-dependency TOML subset parser, and graceful load_config_or_default().
2. Wire Config into TuiController (default sort_mode, preview_lines, surface invalid config warning in status notice) and run_hook (default notify behavior without ever failing hooks on invalid config).
3. Update README.md with a short Configuration section and add unit tests for defaults, partial configs, comments/quoting, and invalid config handling.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added optional ~/.config/jeesh/config.toml support via zero-dependency src/config.rs (honoring JEESH_CONFIG and XDG_CONFIG_HOME) with sort, preview_lines, and notify settings. Missing files fall back silently to defaults; invalid files warn without crashing jeesh hook or the TUI. Wired config into TuiController and run_hook, documented in README.md, and verified with 91 passing tests via make check.
<!-- SECTION:FINAL_SUMMARY:END -->
