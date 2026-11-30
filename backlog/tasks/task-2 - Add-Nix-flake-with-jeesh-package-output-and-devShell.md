---
id: TASK-2
title: Add Nix flake with jeesh package output and devShell
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:45:00Z'
updated_date: '2026-11-30T08:52:00Z'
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
- [x] #1 `flake.nix` and `flake.lock` expose `packages.<system>.default` and `packages.<system>.jeesh` so `nix build` produces a working `jeesh` binary
- [x] #2 `devShells.<system>.default` provides Rust (`rustc`, `cargo`, `clippy`, `rustfmt`), `gnumake`, `nodejs_22`, `tmux`, and puts `$PWD/tools/bin` on `PATH` so `backlog` works in `nix develop`
- [x] #3 `shell.nix` stays working for `nix-shell` and `.envrc` (`use nix`) users without duplicating divergent package lists
- [x] #4 `nix flake check` passes cleanly without touching any live user tmux server
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create `flake.nix` with `nixpkgs` (`nixos-unstable`) as its sole input and a `forAllSystems` helper.
2. Package `jeesh` with `pkgs.rustPlatform.buildRustPackage` using `cargoLock.lockFile = ./Cargo.lock`, filtered Rust sources (`Cargo.toml`, `Cargo.lock`, `src`, `tests`), and `nativeCheckInputs = [ pkgs.tmux ]` so isolated tmux integration tests run in the Nix sandbox; export as both `packages.<system>.jeesh` and `packages.<system>.default`.
3. Share `shell.nix` as the single devShell definition (`devShells.<system>.default = import ./shell.nix { inherit pkgs; };`) so `nix develop`, `nix-shell`, and `.envrc` stay identical without extra inputs.
4. Stage `flake.nix`, generate `flake.lock`, and verify `nix build` + `./result/bin/jeesh --version`, `nix develop --command ...`, `nix-shell --run ...`, and `nix flake check`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added minimal `flake.nix` (single `nixpkgs` input, `forAllSystems` across Linux/macOS) building `jeesh` via `rustPlatform.buildRustPackage` with `nativeCheckInputs = [ pkgs.tmux ]` and delegating `devShells.<system>.default` to `shell.nix`. Verified `nix build`, `nix build .#jeesh`, `./result/bin/jeesh --version/--help`, `nix develop`, `nix-shell`, and `nix flake check`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added `flake.nix` and `flake.lock` exposing `packages.<system>.default`/`jeesh`, `devShells.<system>.default` (reusing `shell.nix` as the single source of truth), and `checks.<system>.jeesh`. Verified `nix build`, `nix develop`, `nix-shell`, and `nix flake check` all pass including all 16 tests (with isolated tmux integration tests) inside the Nix sandbox.
<!-- SECTION:FINAL_SUMMARY:END -->
