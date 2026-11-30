---
id: TASK-17
title: Add optional notify-send alerts on waiting and idle hook transitions
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T14:09:00Z'
updated_date: '2026-11-30T14:21:00Z'
labels:
  - rust
  - hooks
  - cli
milestone: m-4
dependencies: []
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When an agent running in a background tmux pane finishes or blocks on approval, users benefit from an optional desktop alert without repeatedly opening jeesh to poll.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `jeesh hook` supports opt-in desktop notifications (via `--notify` flag or `JEESH_NOTIFY=1`, disabled by default) triggered only when a pane transitions into `waiting` or `idle` (suppressing duplicate alerts when the prior recorded status was already the same)
- [x] #2 Notifications are suppressed when the target pane is currently the active pane of an attached tmux client so alerts fire only for background agents, and missing tmux or `notify-send` degrades silently so `jeesh hook` still writes state, emits `{}`, and exits `0`
- [x] #3 Notification title and body clearly identify the agent (`claude`/`agy`), status (`waiting`/`idle`), target session/window when resolvable, and hook message if present
- [x] #4 Unit tests verify transition deduplication, opt-in gating, active-pane suppression, and `notify-send` command construction, plus CLI integration tests with a fake `notify-send` script verify invocation and graceful fallback when unavailable
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add PaneActivity and TmuxClient::pane_activity(pane_id) in src/tmux.rs querying session_name, window_index, session_attached, window_active, and pane_active to distinguish background panes from focused attached panes.
2. Create src/notify.rs (exported from src/lib.rs) with NOTIFY_ENV, notify_enabled, should_notify_transition, Notification, build_notification, notify_send_args, and best-effort dispatch_notify_send.
3. Add --notify to Command::Hook in src/cli.rs and wire opt-in transition-deduplicated background notifications into run_hook in src/main.rs so missing tmux or notify-send still writes state, emits {}, and exits 0.
4. Add unit tests in src/notify.rs and src/tmux.rs, plus CLI integration tests in tests/cli_hook_notify.rs using a fake notify-send script on PATH (testing --notify, JEESH_NOTIFY=1, deduplication, default-off gating, and graceful fallback when notify-send is absent), then verify with make fmt && make check and nix flake check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added PaneActivity / TmuxClient::pane_activity in src/tmux.rs, opt-in background notification logic in src/notify.rs (JEESH_NOTIFY / --notify, transition deduplication, focus suppression, notify-send dispatch), wired --notify into Command::Hook in src/cli.rs and run_hook in src/main.rs, and added unit + CLI integration tests in tests/cli_hook_notify.rs. Verified with make fmt && make check (83/83 tests, clippy clean) and nix flake check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented optional desktop alerts via notify-send on background agent waiting/idle hook transitions (src/notify.rs, src/tmux.rs, src/cli.rs, src/main.rs). Opt-in via --notify or JEESH_NOTIFY=1, deduplicates repeated states, suppresses alerts for focused attached panes, and degrades silently when tmux or notify-send is absent. Verified with 83/83 tests passing, clippy clean, and nix flake check.
<!-- SECTION:FINAL_SUMMARY:END -->
