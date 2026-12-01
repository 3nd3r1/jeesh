---
id: TASK-27
title: Add agent-ready setup guide and copy-paste onboarding prompt in README
status: To Do
assignee: []
created_date: '2026-12-01T09:03:00Z'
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
- [ ] #1 A self-contained `docs/agent-setup.md` file covers installing `jeesh`, wiring Claude Code and `agy` hooks (including detecting Nix/Home-Manager/dotfiles-managed configs), adding the tmux popup binding, and verifying the setup
- [ ] #2 `README.md` includes a prominent copy-paste prompt (referencing the raw GitHub URL to `docs/agent-setup.md`) that users can paste directly into Claude Code or `agy`
- [ ] #3 `jeesh init` references the agent setup guide when it encounters read-only or symlink-managed config files
<!-- AC:END -->
