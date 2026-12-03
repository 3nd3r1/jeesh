---
id: TASK-34
title: Add `jeesh spawn` CLI command and configurable spawn presets
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
labels: []
milestone: m-9
dependencies: []
priority: medium
type: feature
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Spawning currently only launches default `claude` or `agy` commands in an existing session. Add a `jeesh spawn` CLI subcommand and support optional working directory, initial prompt, and custom command flags or presets in `config.toml`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh spawn` starts an agent window with optional session, directory, agent/preset, and initial prompt
- [ ] #2 Optional spawn presets in `config.toml` are available in the TUI and Web UI spawn pickers
<!-- AC:END -->
