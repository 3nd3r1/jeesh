---
id: TASK-30
title: Add kill/close agent pane action in TUI, Web UI, and CLI
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T07:53:00Z'
updated_date: '2026-12-04T14:53:00Z'
labels: []
milestone: m-8
dependencies: []
references:
  - src/tmux.rs
  - src/cli.rs
  - src/tui/state.rs
  - src/tui/app.rs
  - src/tui/ui.rs
  - src/web/mod.rs
  - src/web/index.html
priority: high
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users can spawn new agent windows from `jeesh` but currently have to jump out to tmux to close finished ones. Add a confirmed close/kill pane action across the core engine, TUI, Web UI, and `jeesh kill <pane>` CLI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Core engine exposes a validated pane close/kill operation and `jeesh kill <pane>` works from the CLI
- [x] #2 TUI and Web UI allow closing the selected agent pane with confirmation
- [x] #3 Stale hook state is cleaned up after closing a pane and tests cover the flow
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Core engine: add TmuxClient::kill_pane_args and TmuxClient::kill_pane in src/tmux.rs and StateStore::remove in src/state.rs to delete a closed pane hook state file cleanly.
2. CLI: add `jeesh kill <pane>` subcommand and help text in src/cli.rs and wire run_kill in src/main.rs (kill pane + remove hook state).
3. TUI: add InputMode::ConfirmKill, ConfirmKillState, and AppAction::KillPane in src/tui/state.rs triggered by `x`, render the confirmation modal and footer hints in src/tui/ui.rs, and execute kill + state cleanup + refresh in src/tui/app.rs.
4. Web API & UI: add POST /api/panes/<pane>/kill in src/web/mod.rs (kill pane + remove hook state) and add a confirmed Close button + confirmation modal in src/web/index.html (topbar and grid cards).
5. Tests & verification: add unit and isolated tmux integration tests covering core, CLI, TUI, and Web kill + hook state cleanup, inspect rendered TUI/Web UI output, and run `make check`.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added confirmed pane close/kill across core, CLI, TUI, and Web UI: TmuxClient::kill_pane_args/kill_pane in src/tmux.rs, StateStore::remove in src/state.rs, `jeesh kill <pane>` in src/cli.rs and src/main.rs, TUI `x` Close Pane confirmation modal (y/Enter confirm, n/Esc cancel) in src/tui/{state,ui,app}.rs, and Web UI POST /api/panes/<pane>/kill plus Close button and confirmation modal in src/web/{mod.rs,index.html}. Verified hook state cleanup and error handling across unit tests, isolated tmux integration tests (tests/cli_kill.rs, tests/web_api.rs, src/tui/app.rs), live TUI capture inspection, JS syntax check, and `nix-shell --run "make check"` (all 121 tests pass).
<!-- SECTION:FINAL_SUMMARY:END -->
