---
id: TASK-47
title: Clean up desktop notification formatting and context
status: Done
assignee:
  - '@agy'
created_date: '2026-12-08T13:06:00Z'
updated_date: '2026-12-08T13:08:00Z'
labels: []
milestone: m-8
dependencies: []
priority: high
type: enhancement
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Desktop notifications currently repeat jeesh in the bold summary (e.g. jeesh: claude waiting), waste the headline on generic agent/status labels, and dump raw hook strings (like NO_TOOL_CALL, idle_prompt, or verbose Claude permission boilerplate) into the body without project or conversation context. Redesign notifications so the headline surfaces the project and clear human status (Done / Needs approval / Needs input) and the body shows concise action, conversation title, and compact agent/window metadata.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Notification summary omits redundant jeesh: prefix and shows <project> · <status> (Done, Needs approval, Needs input), falling back to agent name when tmux is unavailable
- [x] #2 Pane activity lookup resolves cwd and pane_title in the existing single tmux display-message call so notifications include project name and conversation title (agy summaries DB, cleaned Claude pane title, or first_prompt fallback)
- [x] #3 Noisy hook messages (verbose Claude permission/input boilerplate, raw snake_case notification_type values, boilerplate Stop termination reasons, and duplicate first_prompt echoes) are normalized or filtered out
- [x] #4 Unit tests in src/notify.rs, src/tmux.rs, and integration tests in tests/cli_hook_notify.rs cover the new formatting and make check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend PaneActivity and PANE_ACTIVITY_FORMAT in src/tmux.rs to include cwd and pane_title in the single display-message call.
2. Redesign build_notification in src/notify.rs with NotificationContext (project, conversation title), clean human status labels (Done / Needs approval / Needs input), and hook message normalization/filtering.
3. Resolve conversation title in src/main.rs run_hook (agy summaries DB, cleaned Claude pane title, or first_prompt fallback) only when a notification will actually fire.
4. Update unit and integration tests and verify with make check.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Redesigned desktop notifications so the bold summary surfaces <project> · <status> (Done, Needs approval, Needs input) without repeating jeesh:, and the body shows concise actions, conversation titles (agy summaries DB, cleaned Claude pane title, or first_prompt fallback), and compact <agent> · <session>:<window> metadata. Extended PANE_ACTIVITY_FORMAT to fetch cwd and pane_title in the existing single tmux display-message call and filtered boilerplate hook strings. Verified with nix-shell --run "make check" (fmt, clippy -D warnings, and all unit + integration tests passing).
<!-- SECTION:FINAL_SUMMARY:END -->
