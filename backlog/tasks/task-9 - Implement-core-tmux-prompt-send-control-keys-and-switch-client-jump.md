---
id: TASK-9
title: Implement core tmux prompt send, control keys, and switch-client jump
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T12:54:00Z'
updated_date: '2026-11-30T12:57:00Z'
labels:
  - rust
  - tmux
  - core
milestone: m-2
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh must send multiline prompts, approval/interrupt keys, and optional focus jumps to live agent panes solely via tmux commands (`load-buffer`/`paste-buffer -p`, `send-keys`, `switch-client`) without nesting PTYs or cluttering tmux buffers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `TmuxClient` implements `send_prompt(pane_id, text)` using `load-buffer -b jeesh -`, `paste-buffer -d -p -b jeesh -t <pane_id>`, and `send-keys -t <pane_id> Enter`, leaving no leftover `jeesh` paste buffer behind
- [x] #2 `TmuxClient` implements `send_key(pane_id, key)` and typed `ControlKey` (`Enter`, `Escape`, `C-c`, `Up`, `Down`) via `tmux send-keys -t <pane_id> <key>`, plus `jump_to_pane(pane_id)` via `tmux switch-client -t <pane_id>`
- [x] #3 All send/jump operations validate `pane_id` before spawning tmux and reject empty key names or empty prompts cleanly
- [x] #4 Unit tests verify exact tmux command argument construction for buffer load, bracketed paste, send-keys, and switch-client, and isolated tmux integration tests verify multiline/quoted prompt delivery, bracketed paste, buffer cleanup, and control key delivery
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `PASTE_BUFFER_NAME`, `ControlKey` (`Accept`/`Reject`/`Interrupt`/`Up`/`Down`), and `resolve_key_name` to `src/tmux.rs`.
2. Add pure tmux arg builders (`load_buffer_args`, `paste_buffer_args`, `send_keys_args`, `switch_client_args`) and execution methods (`send_prompt`, `send_control_key`, `send_key`, `jump_to_pane`) to `TmuxClient`, validating pane IDs, rejecting empty prompts/keys, and cleaning up the `jeesh` buffer even if paste fails.
3. Add unit tests for all arg builders, alias resolution, and validation errors.
4. Add isolated tmux integration tests in `tests/tmux_send.rs` verifying multiline/quoted prompt delivery, bracketed paste framing, zero leftover paste buffers, control key (`C-c`) delivery, and error cleanup.
5. Run `make fmt` and `make check` inside `nix-shell`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `ControlKey`, `resolve_key_name`, pure arg builders (`load_buffer_args`, `paste_buffer_args`, `delete_buffer_args`, `send_keys_args`, `switch_client_args`), and `send_prompt`/`send_control_key`/`send_key`/`jump_to_pane` to `src/tmux.rs`. Added isolated tmux integration tests in `tests/tmux_send.rs` verifying bracketed paste framing, multiline/quoted prompts, zero leftover buffers (including after failed paste), and `C-c` delivery. Verified with `nix-shell --run 'make fmt && make check'` (50/50 tests pass, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented core tmux prompt sending (`load-buffer -b jeesh -` + `paste-buffer -d -p -b jeesh -t <pane>` + `send-keys Enter`), typed/aliased control key delivery (`ControlKey`, `send_key`), and `switch-client -t <pane>` jump in `src/tmux.rs`. Verified with unit tests and isolated tmux integration tests (`tests/tmux_send.rs`, 50/50 passing).
<!-- SECTION:FINAL_SUMMARY:END -->
