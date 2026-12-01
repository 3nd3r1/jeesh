---
id: TASK-25
title: Add optional ~/.config/jeesh/config.toml for user preferences
status: To Do
assignee: []
created_date: '2026-12-01T09:01:00Z'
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
- [ ] #1 Missing `~/.config/jeesh/config.toml` falls back cleanly to built-in defaults with no error
- [ ] #2 Supported settings include default sort mode (`recent` | `project`), `preview_lines`, and default `notify` behavior
- [ ] #3 Invalid config files produce a clear error or warning without crashing agent hooks
- [ ] #4 Unit tests cover default loading, partial configs, and invalid config handling
<!-- AC:END -->
