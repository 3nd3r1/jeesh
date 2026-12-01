---
id: TASK-22
title: Document `jeesh web` usage and verify Nix flake build
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T08:35:00Z'
updated_date: '2026-12-01T11:14:00Z'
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
- [x] #1 README documents `jeesh web` flags, capabilities, and security note on non-localhost binding
- [x] #2 `make check` and `nix flake check` pass cleanly with all web tests included
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Document `jeesh web` subcommand, flags (`--host`, `--port`), browser dashboard capabilities, and non-localhost binding security note in README.md.
2. Run `nix-shell --run "make check"` and `nix flake check` to verify the full sandboxed Nix build and test suite including web tests.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Documented `jeesh web` subcommand, flags (`--host`, `--port`), browser dashboard capabilities, and non-localhost binding security note in README.md. Verified both `make check` (102 passing tests) and full sandboxed `nix flake check` pass cleanly with zero new Cargo dependencies.
<!-- SECTION:FINAL_SUMMARY:END -->
