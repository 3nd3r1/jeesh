---
id: TASK-19
title: Integrate jeesh package, agent hooks, and tmux popup binding in dotfiles
status: To Do
assignee: []
created_date: '2026-11-30T14:49:00Z'
labels:
  - nix
  - tmux
  - hooks
milestone: m-5
dependencies:
  - TASK-18
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: chore
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live status badges and the C-a a popup workflow require jeesh on PATH, Claude Code and agy lifecycle hooks wired in Home Manager, and a non-intrusive tmux display-popup binding in ~/dotfiles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `~/dotfiles` adds the `jeesh` flake input, exposes `pkgs.jeesh` via overlay, and installs it via a dedicated Home Manager module imported in `profiles/bean/home.nix`
- [ ] #2 `~/dotfiles/modules/home-manager/apps/claude-code.nix` wires `UserPromptSubmit`, `PreToolUse`, `Notification --notify`, and `Stop --notify` hooks, and `antigravity-cli.nix` manages `~/.gemini/config/hooks.json` with verified `agy` hooks
- [ ] #3 `~/dotfiles/modules/home-manager/shells/lib/tmux/default.nix` binds `a` (`C-a a`) to `display-popup -E -w 90% -h 85% "jeesh"` without touching `status-*` options or user tmux hooks
- [ ] #4 `~/dotfiles` Home Manager configuration evaluates cleanly (`nix build` / dry-run check) and `jeesh` flake checks remain green
<!-- AC:END -->
