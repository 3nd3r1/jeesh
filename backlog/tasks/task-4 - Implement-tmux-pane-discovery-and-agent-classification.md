---
id: TASK-4
title: Implement tmux pane discovery and agent classification
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:54:00Z'
updated_date: '2026-11-30T08:58:00Z'
labels:
  - rust
  - tmux
  - core
milestone: m-1
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh needs to discover already-running Claude Code and Antigravity CLI panes across all sessions in the existing tmux server without touching global tmux options or spawning a competing server. A clean core tmux discovery module will feed both the CLI list command and the future TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Core module defines `AgentKind` (`claude`, `agy`, extensible to future agents like `codex` and `opencode`) and `PaneInfo` (`pane_id`, `session_name`, `window_index`, `window_name`, `command`, `cwd`, `title`, `pid`, `agent`) with JSON serialization
- [x] #2 Tmux client runs `tmux list-panes -a -F ...` using a safe field separator that handles `|` and spaces in titles/paths, supports targeting an explicit socket for isolated tests while defaulting to the ambient server, and treats "no server running" as an empty pane list
- [x] #3 Unit tests cover tmux command construction, pane output parsing (including special characters and empty fields), and agent classification (`claude`, `agy`, and ignoring non-agent panes)
- [x] #4 Isolated tmux integration test verifies discovering panes across multiple sessions and windows without touching the live user tmux server
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `serde` (with `derive`) and `serde_json` to `Cargo.toml` and expand `jeesh::Error` with I/O, tmux, and parse error variants.
2. Create `src/agent.rs` defining `AgentKind` (`Claude`, `Agy`) and `PaneInfo` with JSON serialization and extensible command classification.
3. Create `src/tmux.rs` implementing `TmuxClient` (ambient default with optional `JEESH_TMUX_SOCKET` and explicit socket constructor for tests), pure `list-panes -a` arg construction using ASCII unit separator (`\x1f`), resilient line parsing, and graceful "no server running" handling.
4. Add unit tests for command construction, parsing edge cases (`|`, spaces, empty titles), and agent classification, plus isolated tmux integration tests in `tests/tmux_discovery.rs`.
5. Run `make fmt`, `make check`, and `nix flake check` to confirm Cargo.lock and Nix build stay green.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added serde/serde_json, `src/agent.rs` (`AgentKind`, `PaneInfo`), `src/tmux.rs` (`TmuxClient` with ASCII unit separator `\x1f`, ambient/socket targeting, and no-server handling), and `tests/tmux_discovery.rs`. Verified with `nix-shell --run 'make fmt && make check'` (24/24 tests passing, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented core tmux pane discovery and agent classification (`src/agent.rs`, `src/tmux.rs`) with JSON serialization, safe `\x1f` delimiter parsing, graceful no-server handling, unit tests, and isolated tmux integration tests (`tests/tmux_discovery.rs`). Verified with `make fmt && make check` (24/24 tests pass).
<!-- SECTION:FINAL_SUMMARY:END -->
