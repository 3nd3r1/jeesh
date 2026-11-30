---
id: TASK-13
title: Wire interactive TUI runtime loop, live polling, and default jeesh entrypoint
status: To Do
assignee: []
created_date: '2026-11-30T13:32:00Z'
updated_date: '2026-11-30T13:32:00Z'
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
- [ ] #1 Running `jeesh` with no subcommand enters raw mode and alternate screen to launch the interactive TUI, and reliably restores terminal state on normal exit (`q`), pane jump (`o`), errors, and panics
- [ ] #2 Running `jeesh` without an interactive TTY exits non-zero with a clear error message instead of hanging or corrupting output, with `tests/cli_smoke.rs` updated to verify this behavior
- [ ] #3 The event loop polls live agent discovery (`discover_default_agents`) and selected-pane preview (`capture_pane`) every 250-500ms while staying responsive to keystrokes, triggering an immediate refresh after sending prompts or control keys
- [ ] #4 Normal-mode and prompt actions dispatch through `TmuxClient` (`send_prompt`, `send_control_key`, `jump_to_pane`), surfacing tmux failures in the status line without crashing; `o` restores the terminal cleanly before or around switching client to the selected pane
- [ ] #5 Integration tests against an isolated `TestTmux` server verify live discovery/capture refresh and prompt/control-key dispatch through the TUI controller, and both `make check` and `nix flake check` pass
<!-- AC:END -->
