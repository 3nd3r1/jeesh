---
id: TASK-13
title: Wire interactive TUI runtime loop, live polling, and default jeesh entrypoint
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T13:32:00Z'
updated_date: '2026-11-30T13:51:00Z'
labels:
  - rust
  - tui
  - tmux
  - cli
milestone: m-3
dependencies:
  - TASK-12
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Running jeesh with no subcommand currently hits an unimplemented stub; wiring terminal lifecycle management, periodic discovery and capture polling, and TmuxClient action dispatch completes the interactive popup console for v1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Running `jeesh` with no subcommand enters raw mode and alternate screen to launch the interactive TUI, and reliably restores terminal state on normal exit (`q`), pane jump (`o`), errors, and panics
- [x] #2 Running `jeesh` without an interactive TTY exits non-zero with a clear error message instead of hanging or corrupting output, with `tests/cli_smoke.rs` updated to verify this behavior
- [x] #3 The event loop polls live agent discovery (`discover_default_agents`) and selected-pane preview (`capture_pane`) every 250-500ms while staying responsive to keystrokes, triggering an immediate refresh after sending prompts or control keys
- [x] #4 Normal-mode and prompt actions dispatch through `TmuxClient` (`send_prompt`, `send_control_key`, `jump_to_pane`), surfacing tmux failures in the status line without crashing; `o` restores the terminal cleanly before or around switching client to the selected pane
- [x] #5 Integration tests against an isolated `TestTmux` server verify live discovery/capture refresh and prompt/control-key dispatch through the TUI controller, and both `make check` and `nix flake check` pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create src/tui/app.rs with TuiController (wrapping AppState, TmuxClient, StateStore, and Claude sessions dir), TerminalGuard + panic hook for safe raw-mode/alternate-screen restoration, TTY check, 300ms discovery/capture polling loop, and jump-after-restore handling.
2. Export run_tui from src/tui/mod.rs, remove temporary dead_code allows, and wire Command::Tui => tui::run_tui() in src/main.rs.
3. Update tests/cli_smoke.rs to verify running jeesh without a TTY exits non-zero with a clear error message.
4. Add isolated tmux integration tests for TuiController verifying live discovery/hook enrichment, ANSI capture refresh, prompt submission, control-key interrupt dispatch, and selection-change preview refresh.
5. Verify with nix-shell --run 'make fmt && make check' and nix flake check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented TuiController, TerminalGuard + panic hook restoration, TTY check, 300ms discovery/capture polling loop, and jump-after-restore in src/tui/app.rs; wired Command::Tui => tui::run_tui() in src/main.rs; updated tests/cli_smoke.rs; added isolated tmux controller integration tests. Verified with make fmt && make check (68/68 tests, clippy clean) and nix flake check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Wired the interactive TUI runtime loop, 300ms live discovery/capture polling, TmuxClient action dispatch, TTY guard, and panic-safe terminal restoration as the default jeesh entrypoint (src/tui/app.rs, src/main.rs). Verified with 68/68 passing tests (including isolated tmux controller tests and non-TTY smoke test), clippy clean, and nix flake check.
<!-- SECTION:FINAL_SUMMARY:END -->
