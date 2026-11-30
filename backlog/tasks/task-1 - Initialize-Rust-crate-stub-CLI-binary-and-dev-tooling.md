---
id: TASK-1
title: Initialize Rust crate, stub CLI binary, and dev tooling
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:44:00Z'
updated_date: '2026-11-30T08:49:00Z'
labels:
  - rust
  - cli
  - setup
milestone: m-0
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
  - backlog/decisions/decision-1 - Use-Rust-with-Ratatui-for-jeesh.md
priority: high
type: chore
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The repo was bootstrapped with Go tooling copied from another project, while decision-1 chose Rust with Ratatui for jeesh. Before adding Nix packaging or tmux integration tests, we need the Rust crate layout that keeps the core engine separate from CLI/TUI frontends, a stub CLI matching the planned command surface, and working Rust lint/format/test commands.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo project compiles cleanly and separates the core library crate (`src/lib.rs`) from the `jeesh` binary entrypoint (`src/main.rs`)
- [x] #2 `jeesh --help` and `jeesh --version` succeed, and the planned subcommands (`hook`, `list`, `capture`, `send`) plus the default TUI entrypoint parse cleanly and exit with a clear unimplemented status
- [x] #3 Leftover Go setup (`.golangci.yml`, Go commands in `Makefile`, Go packages in `shell.nix`) is replaced with Rust tooling (`rustc`, `cargo`, `clippy`, `rustfmt`) while keeping `tmux`, `gnumake`, `nodejs_22`, and `tools/bin` on `PATH` in `shell.nix`
- [x] #4 `make check` runs `clippy` and `cargo test` cleanly, `make fmt` formats Rust code, and `/target/` is ignored in `.gitignore`
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Replace Go tooling with Rust tooling in `shell.nix`, `Makefile`, `.gitignore`, and remove `.golangci.yml`.
2. Initialize `Cargo.toml` (edition 2024) with library (`src/lib.rs`) and binary (`src/main.rs`) targets, keeping core engine modules separate from CLI wiring.
3. Implement a clean, dependency-free CLI parser in `src/cli.rs` supporting `--help`, `--version`, default TUI stub, and `hook`, `list`, `capture`, `send` subcommand stubs with unit tests.
4. Run `make fmt`, `make check` (`clippy` + `cargo test`), and verify `jeesh` CLI invocations inside `nix-shell`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Replaced Go tooling with Rust (edition 2024, zero external dependencies). Verified inside nix-shell with `make fmt`, `make check` (clippy + 13 passing tests across lib, bin, and cli_smoke), and direct `jeesh --help`/`--version` runs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Initialized the Rust `jeesh` crate (splitting `src/lib.rs` core from `src/main.rs` + `src/cli.rs` CLI wiring), added stub commands for TUI, `hook`, `list`, `capture`, and `send`, replaced leftover Go setup in `shell.nix`, `Makefile`, and `.golangci.yml` with Rust tooling, and ignored `/target/`. Verified with `nix-shell --run 'make fmt && make check'` (13/13 tests pass, clippy clean).
<!-- SECTION:FINAL_SUMMARY:END -->
