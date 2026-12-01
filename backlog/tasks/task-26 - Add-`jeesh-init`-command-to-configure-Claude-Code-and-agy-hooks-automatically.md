---
id: TASK-26
title: Add `jeesh init` command to configure Claude Code and agy hooks automatically
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T09:01:00Z'
updated_date: '2026-12-01T09:45:00Z'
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
- [x] #1 `jeesh init` idempotently merges `jeesh` hooks into `~/.claude/settings.json` and `~/.gemini/config/hooks.json` without overwriting existing user settings or hooks
- [x] #2 Supports `--dry-run` to preview changes and detects read-only/Nix-store symlinks, printing the snippet or agent-ready setup prompt instead of failing
- [x] #3 Prints the recommended tmux popup keybinding snippet and explains next steps
- [x] #4 Unit tests cover fresh files, merging into existing configs, idempotency on repeated runs, and read-only/symlink handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create src/init.rs (exported from src/lib.rs) with pure JSON merging functions for Claude Code (~/.claude/settings.json) and agy (~/.gemini/config/hooks.json) hooks, idempotency checks, read-only/symlink detection, --dry-run preview, and clear summary + tmux popup binding + agent-setup guide reference.
2. Add Command::Init { dry_run, no_notify } to src/cli.rs and wire run_init in src/main.rs.
3. Add unit tests covering fresh files, merging into existing configs without clobbering user settings/hooks, idempotency on repeated runs, dry-run mode, and read-only/symlink handling.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added `jeesh init [--dry-run] [--no-notify]` in src/init.rs and wired it into src/cli.rs and src/main.rs. Idempotently merges Claude Code (~/.claude/settings.json) and agy (~/.gemini/config/hooks.json) hooks while preserving existing user settings/hooks, detects read-only or Nix/Home-Manager symlinks without failing (printing snippets + agent-setup guide URL), and outputs the recommended tmux popup binding. Verified with 96 passing tests via make check and live `jeesh init --dry-run`.
<!-- SECTION:FINAL_SUMMARY:END -->
