---
id: TASK-1
title: Initialize Rust crate, stub CLI binary, and dev tooling
status: To Do
assignee: []
created_date: '2026-11-30T08:44:00Z'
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
- [ ] #1 Cargo project compiles cleanly and separates the core library crate (`src/lib.rs`) from the `jeesh` binary entrypoint (`src/main.rs`)
- [ ] #2 `jeesh --help` and `jeesh --version` succeed, and the planned subcommands (`hook`, `list`, `capture`, `send`) plus the default TUI entrypoint parse cleanly and exit with a clear unimplemented status
- [ ] #3 Leftover Go setup (`.golangci.yml`, Go commands in `Makefile`, Go packages in `shell.nix`) is replaced with Rust tooling (`rustc`, `cargo`, `clippy`, `rustfmt`) while keeping `tmux`, `gnumake`, `nodejs_22`, and `tools/bin` on `PATH` in `shell.nix`
- [ ] #4 `make check` runs `clippy` and `cargo test` cleanly, `make fmt` formats Rust code, and `/target/` is ignored in `.gitignore`
<!-- AC:END -->
