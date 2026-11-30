---
id: TASK-3
title: Add isolated tmux integration test harness
status: To Do
assignee: []
created_date: '2026-11-30T08:45:00Z'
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
- [ ] #1 A reusable Rust integration test helper starts an isolated tmux server on a dedicated socket (`tmux -L jeesh-test-...`) with `$TMUX` cleared so tests never connect to the user's live tmux server
- [ ] #2 The harness reliably tears down its tmux server on drop, including when a test panics, leaving no stray tmux servers behind
- [ ] #3 A smoke integration test creates sessions/panes on the isolated socket, verifies `list-panes -a` output against it, and runs cleanly via `cargo test`
<!-- AC:END -->
