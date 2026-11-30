---
id: TASK-3
title: Add isolated tmux integration test harness
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:45:00Z'
updated_date: '2026-11-30T08:50:00Z'
labels:
  - rust
  - tmux
  - testing
milestone: m-0
dependencies:
  - TASK-1
references:
  - AGENTS.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh must stay a guest in the user's live tmux server and never mutate user sessions or global status options. Future milestones (m-1 pane discovery and m-2 capture/send) need real tmux integration tests, so m-0 should provide a reusable isolated tmux socket harness before any tmux behavior is implemented.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reusable Rust integration test helper starts an isolated tmux server on a dedicated socket (`tmux -L jeesh-test-...`) with `$TMUX` cleared so tests never connect to the user's live tmux server
- [x] #2 The harness reliably tears down its tmux server on drop, including when a test panics, leaving no stray tmux servers behind
- [x] #3 A smoke integration test creates sessions/panes on the isolated socket, verifies `list-panes -a` output against it, and runs cleanly via `cargo test`
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create a reusable `TestTmux` harness in `tests/common/mod.rs` that spawns an isolated tmux server via `tmux -L jeesh-test-<id> -f /dev/null` with a dedicated short `TMUX_TMPDIR` and `TMUX`/`TMUX_PANE` stripped from the child environment.
2. Provide ergonomic helpers (`command`, `run`, `try_run`, `new_session`, `new_window`, `list_panes`) and a `Drop` implementation that kills the isolated tmux server and removes its temporary socket directory even on unwind/panic.
3. Add `tests/tmux_harness.rs` covering multi-session pane creation + `list-panes -a` verification and panic-unwind server teardown.
4. Verify inside `nix-shell` with `make fmt` and `make check`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added reusable `TestTmux` harness in `tests/common/mod.rs` using unique `tmux -L jeesh-test-<pid>-<id> -f /dev/null` sockets under a per-test `TMUX_TMPDIR` with `TMUX`/`TMUX_PANE` removed. Verified with ambient `TMUX`/`TMUX_PANE` exported: all 16 tests pass (3 tmux integration tests in 0.03s), clippy clean, and no stray tmux servers or temp dirs remain.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added an isolated tmux integration test harness (`tests/common/mod.rs`) and smoke suite (`tests/tmux_harness.rs`). Each test spawns a dedicated `tmux -L jeesh-test-... -f /dev/null` server in an isolated `TMUX_TMPDIR` with `TMUX`/`TMUX_PANE` stripped and tears down the server and temp directory on drop (including panic unwinds). Verified via `nix-shell --run 'make check'` with fake ambient `TMUX` set.
<!-- SECTION:FINAL_SUMMARY:END -->
