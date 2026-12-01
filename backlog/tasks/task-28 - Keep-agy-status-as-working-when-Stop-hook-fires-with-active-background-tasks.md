---
id: TASK-28
title: Keep agy status as working when Stop hook fires with active background tasks
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T12:52:00Z'
updated_date: '2026-12-01T13:21:00Z'
labels:
  - agy
  - hooks
dependencies: []
references:
  - src/hook.rs
  - src/notify.rs
  - src/init.rs
priority: high
type: bug
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When an `agy` instance is still actively running work (such as a backgrounded `run_command`, subagent, or workflow), `jeesh` sometimes displays its status as `ready` (`idle`) and fires a premature desktop notification.

### Root Cause (Confirmed Live)

Per the `agy` lifecycle hook contract (`hooks.json` `Stop` event), `agy` fires `Stop` whenever an agent turn ends—including when it pauses to wait for reactive wakeup from a running background task—and includes a `fullyIdle` boolean (`true` only when all background tasks are done).

Observed live on pane `%21` (`miro:4`): `agy` launched a long `nix build` that backgrounded (`1 task(s) · /tasks`) and ended its turn to wait for completion. `agy` fired the `Stop` hook, and `$XDG_RUNTIME_DIR/jeesh/%21.json` immediately flipped to `"status": "idle"` (`ready` in TUI/Web UI) while the build was still running.

In `src/hook.rs`, `HookPayload` does not deserialize `fullyIdle` and `map_event_to_status` unconditionally maps `Stop` to `AgentStatus::Idle`.

### Edge Cases to Verify During Investigation

- **Protojson encoding of `fullyIdle`**: `agy` uses protojson (camelCase). Verify on a live `agy` session whether `fullyIdle` is emitted as `"fullyIdle": false` or omitted when false (proto3 default), while `"fullyIdle": true` is emitted when truly idle.
- **Claude Code & empty stdin compatibility**: Claude Code `Stop` hooks and manual `jeesh hook Stop` calls without stdin JSON do not include `fullyIdle` and must still transition to `idle`.
- **Subagent hooks in the same tmux pane**: Verify whether `agy` subagents/workers running in the same `$TMUX_PANE` emit `SessionStart` or `Stop` hooks with a different `conversationId` that could also overwrite the parent pane status to `idle`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An `agy` `Stop` hook indicating active background tasks (`fullyIdle` is false) keeps the pane status as `working` instead of `idle`/`ready`
- [x] #2 An `agy` `Stop` hook with `fullyIdle: true` transitions the pane status to `idle` (`ready`)
- [x] #3 Premature `--notify` desktop notifications are not sent when `agy` stops with active background tasks
- [x] #4 Claude Code `Stop` hooks and `jeesh hook Stop` invocations without stdin JSON continue to transition to `idle`
- [x] #5 Unit tests cover `agy` `Stop` payloads with `fullyIdle: false`, `fullyIdle: true`, omitted `fullyIdle`, and Claude Code `Stop` payloads
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `agy_fully_idle: Option<bool>` (`#[serde(rename = "fullyIdle")]`) to `HookPayload` in `src/hook.rs` and include it in `infer_agent`.
2. In `build_hook_state` (`src/hook.rs`), map `Stop` events with `fullyIdle == Some(false)` to `AgentStatus::Working` while preserving `AgentStatus::Idle` for `fullyIdle == Some(true)`, omitted `fullyIdle`, Claude Code `Stop`, and empty stdin.
3. Add unit tests in `src/hook.rs` covering `agy` `Stop` with `fullyIdle: false`, `fullyIdle: true`, omitted `fullyIdle`, Claude Code `Stop`, and empty stdin, plus verify notification suppression on `Working -> Working`.
4. Run `nix-shell --run "make check"` to verify formatting, clippy, and all unit/integration tests pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified live `agy` `Stop` payloads via an isolated `.agents/hooks.json` probe: `agy` explicitly emits `"fullyIdle": false` when ending a turn with an active background task, and `"fullyIdle": true` once all background tasks complete.

Implemented `fullyIdle` handling in `src/hook.rs` and added unit test coverage. `nix-shell --run "make check"` passed (fmt, clippy, 103 unit & integration tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Parsed `fullyIdle` from `agy` hook payloads in `src/hook.rs` and kept `Stop` events with `fullyIdle: false` in `AgentStatus::Working` instead of transitioning to `idle` (`ready`) or firing premature `--notify` alerts. Preserved `idle` transitions for `fullyIdle: true`, omitted `fullyIdle`, Claude Code `Stop`, and stdin-less invocations. Verified with `nix-shell --run "make check"` (all 103 tests green).
<!-- SECTION:FINAL_SUMMARY:END -->
