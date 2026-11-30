---
id: TASK-7
title: Implement jeesh list and jeesh list --json CLI output
status: To Do
assignee: []
created_date: '2026-11-30T08:54:00Z'
labels:
  - rust
  - cli
  - tmux
milestone: m-1
dependencies:
  - TASK-6
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
priority: high
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scripts, debugging workflows, and a future desktop frontend need direct CLI access to the enriched list of live agents discovered across tmux sessions without opening the interactive TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh list --json` prints a valid JSON array of enriched `AgentInstance` objects (or `[]` when no agent panes or tmux server are active) and exits 0
- [ ] #2 `jeesh list` prints a concise human-readable summary showing status, agent kind, pane ID, session/window, and display name/title (or a clear empty message when no agents are running)
- [ ] #3 Running `jeesh list` prunes stale hook state files under the runtime state directory
- [ ] #4 Integration tests against the isolated tmux harness with temporary state and Claude session directories verify both `jeesh list --json` and human-readable output end-to-end
<!-- AC:END -->
