---
id: TASK-2
title: Add Nix flake with jeesh package output and devShell
status: To Do
assignee: []
created_date: '2026-11-30T08:45:00Z'
labels:
  - nix
  - packaging
milestone: m-0
dependencies:
  - TASK-1
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: chore
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh needs to be pulled into ~/dotfiles on NixOS / Home Manager as a flake input and provide a reproducible dev environment for contributors and agents. Packaging the stub binary in m-0 validates the Nix build pipeline early before features accumulate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `flake.nix` and `flake.lock` expose `packages.<system>.default` and `packages.<system>.jeesh` so `nix build` produces a working `jeesh` binary
- [ ] #2 `devShells.<system>.default` provides Rust (`rustc`, `cargo`, `clippy`, `rustfmt`), `gnumake`, `nodejs_22`, `tmux`, and puts `$PWD/tools/bin` on `PATH` so `backlog` works in `nix develop`
- [ ] #3 `shell.nix` stays working for `nix-shell` and `.envrc` (`use nix`) users without duplicating divergent package lists
- [ ] #4 `nix flake check` passes cleanly without touching any live user tmux server
<!-- AC:END -->
