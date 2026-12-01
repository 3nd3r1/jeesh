---
id: TASK-27
title: Add agent-ready setup guide and copy-paste onboarding prompt in README
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T09:03:00Z'
updated_date: '2026-12-01T09:46:00Z'
labels:
  - docs
  - onboarding
milestone: m-7
dependencies: []
priority: medium
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users running NixOS, Home Manager, chezmoi, stow, or custom dotfiles cannot always use a static JSON merger. Providing a concise, self-contained setup spec in the repo plus a one-line copy-paste prompt in the README lets any user hand off full jeesh installation, tmux popup binding, and Claude Code / agy hook wiring directly to their coding agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A self-contained `docs/agent-setup.md` file covers installing `jeesh`, wiring Claude Code and `agy` hooks (including detecting Nix/Home-Manager/dotfiles-managed configs), adding the tmux popup binding, and verifying the setup
- [x] #2 `README.md` includes a prominent copy-paste prompt (referencing the raw GitHub URL to `docs/agent-setup.md`) that users can paste directly into Claude Code or `agy`
- [x] #3 `jeesh init` references the agent setup guide when it encounters read-only or symlink-managed config files
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create docs/agent-setup.md as a concise, self-contained setup specification for coding agents (install via shell/Nix/Cargo, detect dotfiles/Home Manager/stow/chezmoi, wire Claude Code & agy hooks, add tmux popup binding, optionally create config.toml, verify).
2. Update README.md with a prominent "Quick setup with an AI agent" copy-paste prompt referencing https://raw.githubusercontent.com/Ender-85/jeesh/main/docs/agent-setup.md, plus document `jeesh init` in Usage and Status hooks.
3. Verify jeesh init references AGENT_SETUP_URL and run make check.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added self-contained docs/agent-setup.md covering installation, Nix/Home-Manager/dotfiles detection, Claude Code and agy hook wiring, tmux popup binding, optional config.toml, and verification. Added a prominent copy-paste onboarding prompt to README.md referencing the raw GitHub URL (3nd3r1/jeesh) and aligned AGENT_SETUP_URL in src/init.rs. Verified via make check (96 passing tests).
<!-- SECTION:FINAL_SUMMARY:END -->
