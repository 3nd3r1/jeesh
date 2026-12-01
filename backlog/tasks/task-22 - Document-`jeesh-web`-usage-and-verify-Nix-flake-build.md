---
id: TASK-22
title: Document `jeesh web` usage and verify Nix flake build
status: To Do
assignee: []
created_date: '2026-12-01T08:35:00Z'
labels:
  - docs
  - web
milestone: m-6
dependencies:
  - TASK-21
priority: medium
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ensure users know how to run the local Web UI (including safe localhost default and remote/Tailscale binding options) and verify the Nix flake builds and passes checks with the new web dependencies and embedded assets.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README documents `jeesh web` flags, capabilities, and security note on non-localhost binding
- [ ] #2 `make check` and `nix flake check` pass cleanly with all web tests included
<!-- AC:END -->
