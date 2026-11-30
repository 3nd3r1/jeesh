---
id: TASK-18
title: Update README with verified agy hooks.json schema and dotfiles snippets
status: To Do
assignee: []
created_date: '2026-11-30T14:49:00Z'
labels:
  - docs
  - hooks
milestone: m-5
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: docs
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Verifying agy customization docs showed global agy hooks live in ~/.gemini/config/hooks.json under a named hook key (with flat SessionStart/PreInvocation/Stop and matcher-wrapped PostToolUse), not settings.json. README.md must show the exact working config.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `README.md` documents the verified `~/.gemini/config/hooks.json` schema for `agy` (named `jeesh` hook, flat `SessionStart`/`PreInvocation`/`Stop`, matcher-wrapped `PostToolUse`) and the verified `~/.claude/settings.json` hook schema for Claude Code
- [ ] #2 `README.md` stays concise, honest about what works vs caveats, and matches `jeesh` CLI flags and keybindings
<!-- AC:END -->
