---
id: TASK-19
title: Integrate jeesh package, agent hooks, and tmux popup binding in dotfiles
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T14:49:00Z'
updated_date: '2026-11-30T14:51:00Z'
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
- [x] #1 `~/dotfiles` adds the `jeesh` flake input, exposes `pkgs.jeesh` via overlay, and installs it via a dedicated Home Manager module imported in `profiles/bean/home.nix`
- [x] #2 `~/dotfiles/modules/home-manager/apps/claude-code.nix` wires `UserPromptSubmit`, `PreToolUse`, `Notification --notify`, and `Stop --notify` hooks, and `antigravity-cli.nix` manages `~/.gemini/config/hooks.json` with verified `agy` hooks
- [x] #3 `~/dotfiles/modules/home-manager/shells/lib/tmux/default.nix` binds `a` (`C-a a`) to `display-popup -E -w 90% -h 85% "jeesh"` without touching `status-*` options or user tmux hooks
- [x] #4 `~/dotfiles` Home Manager configuration evaluates cleanly (`nix build` / dry-run check) and `jeesh` flake checks remain green
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add jeesh flake input (github:3nd3r1/jeesh with nixpkgs.follows) and jeesh commit scope in ~/dotfiles/flake.nix, expose pkgs.jeesh in ~/dotfiles/overlays/default.nix, create ~/dotfiles/modules/home-manager/apps/jeesh.nix, and import it in ~/dotfiles/profiles/bean/home.nix.
2. Wire verified Claude Code hooks into ~/dotfiles/modules/home-manager/apps/claude-code.nix and verified ~/.gemini/config/hooks.json into ~/dotfiles/modules/home-manager/apps/antigravity-cli.nix.
3. Add bind a display-popup -E -w 90% -h 85% "jeesh" to ~/dotfiles/modules/home-manager/shells/lib/tmux/default.nix without touching status-* options or user tmux hooks.
4. Lock/verify Home Manager evaluation with nix build (overriding jeesh to local path for testing) and run jeesh nix flake check, leaving ~/dotfiles ready for the user to review and switch (nh home switch).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Wired jeesh flake input (github:3nd3r1/jeesh), overlay, apps/jeesh.nix, profiles/bean/home.nix import, Claude Code hooks in apps/claude-code.nix, agy ~/.gemini/config/hooks.json in apps/antigravity-cli.nix, and C-a a tmux display-popup binding in shells/lib/tmux/default.nix. Verified homeConfigurations.bean.activationPackage builds cleanly (with --override-input jeesh path:/home/ender/coding/jeesh) and jeesh nix flake check passes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated jeesh into ~/dotfiles (flake input, overlay, Home Manager app module, Claude Code and agy hooks, and C-a a tmux display-popup binding without touching status-* options or user tmux hooks). Verified full Home Manager activationPackage build and jeesh nix flake check.
<!-- SECTION:FINAL_SUMMARY:END -->
