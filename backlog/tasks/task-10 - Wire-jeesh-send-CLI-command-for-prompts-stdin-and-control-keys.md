---
id: TASK-10
title: Wire jeesh send CLI command for prompts, stdin, and control keys
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T12:54:00Z'
updated_date: '2026-11-30T12:58:00Z'
labels:
  - rust
  - cli
  - tmux
milestone: m-2
dependencies:
  - TASK-8
  - TASK-9
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scripts, hooks, and future frontends need a CLI interface to send prompts (inline or piped multiline stdin) and approval/interrupt control keys to any live tmux pane without jumping into it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `jeesh send <pane> <message>...` sends prompt text via bracketed paste + `Enter` and exits 0
- [x] #2 `jeesh send <pane>` with no message arguments reads prompt text from non-TTY stdin (stripping a single trailing newline if present) and exits non-zero if stdin is a TTY or empty
- [x] #3 `jeesh send <pane> --key <key>` sends approval/control keys (supporting semantic aliases `accept`/`reject`/`interrupt` as well as tmux key names like `Enter`, `Escape`, `C-c`, `Up`, `Down`) and exits 0
- [x] #4 End-to-end integration tests against the isolated tmux harness verify inline prompts, multiline piped stdin prompts, `--key` delivery, and invalid/missing pane errors via the `jeesh` binary
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Wire `Command::Send { pane, key, message }` in `src/main.rs` supporting `--key <key>`, inline `<message>...`, and non-TTY piped stdin (stripping a single trailing `\r\n`/`\n` and rejecting empty/TTY stdin cleanly), and update `send` help text in `src/cli.rs`.
2. Add unit tests for single-trailing-newline stripping and update `tests/cli_smoke.rs` so only the default TUI entrypoint remains unimplemented.
3. Add end-to-end integration tests in `tests/cli_send.rs` driving the compiled `jeesh` binary against `TestTmux` for inline prompts, multiline piped stdin prompts, `--key` aliases/raw keys, and invalid/missing pane errors.
4. Verify with `nix-shell --run "make fmt && make check"` and `nix flake check`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Wired `jeesh send <pane> [--key <key> | <message>...]` in `src/main.rs` with non-TTY stdin reading (stripping a single trailing `\r\n`/`\n`), updated `src/cli.rs` help text, updated `tests/cli_smoke.rs`, and added end-to-end CLI tests in `tests/cli_send.rs`. Verified with `nix-shell --run 'make fmt && make check'` (54/54 tests pass, clippy clean) and `nix flake check`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented `jeesh send` CLI wiring for inline prompts, multiline piped stdin (with single trailing newline stripped and empty/TTY rejection), and `--key` delivery with semantic aliases (`accept`, `reject`, `interrupt`) and raw tmux key names (`src/main.rs`, `src/cli.rs`, `tests/cli_send.rs`). Verified with 54 passing tests and `nix flake check`.
<!-- SECTION:FINAL_SUMMARY:END -->
