---
id: TASK-26
title: Add `jeesh init` command to configure Claude Code and agy hooks automatically
status: To Do
assignee: []
created_date: '2026-12-01T09:01:00Z'
labels:
  - feature
  - cli
milestone: m-7
dependencies: []
priority: high
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asking new users to hand-edit JSON hook files creates unnecessary onboarding friction. A dedicated `jeesh init` subcommand should safely wire Claude Code and `agy` hooks automatically while handling read-only Nix/Home-Manager symlinks gracefully.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh init` idempotently merges `jeesh` hooks into `~/.claude/settings.json` and `~/.gemini/config/hooks.json` without overwriting existing user settings or hooks
- [ ] #2 Supports `--dry-run` to preview changes and detects read-only/Nix-store symlinks, printing the snippet or agent-ready setup prompt instead of failing
- [ ] #3 Prints the recommended tmux popup keybinding snippet and explains next steps
- [ ] #4 Unit tests cover fresh files, merging into existing configs, idempotency on repeated runs, and read-only/symlink handling
<!-- AC:END -->
