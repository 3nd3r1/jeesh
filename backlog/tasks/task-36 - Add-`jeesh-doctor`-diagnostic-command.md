---
id: TASK-36
title: Add `jeesh doctor` diagnostic command
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
updated_date: '2026-12-03T12:24:00Z'
labels: []
milestone: m-10
dependencies: []
references:
  - src/cli.rs
  - src/init.rs
  - src/config.rs
  - src/state.rs
priority: medium
type: feature
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When hooks or notifications are not firing, users currently have to inspect tmux, JSON config files, and runtime state manually. Add a `jeesh doctor` command to check setup health in one pass.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh doctor` checks tmux connectivity, Claude Code and `agy` hook wiring, `config.toml` validity, runtime state directory, and `notify-send` availability
- [ ] #2 Output clearly distinguishes passing checks from actionable warnings or errors
- [ ] #3 Exits non-zero when hard errors are detected and unit/CLI tests cover healthy, warning, and error states
<!-- AC:END -->
