---
id: TASK-35
title: Surface git branch in agent discovery and sidebars
status: To Do
assignee: []
created_date: '2026-12-03T07:54:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-9
dependencies:
  - TASK-40
references:
  - src/discovery.rs
  - src/tui/ui.rs
  - src/web/index.html
priority: medium
type: enhancement
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Running multiple panes in the same repository (especially across git worktrees or feature branches) makes them hard to tell apart even with conversation titles (TASK-39/TASK-40). Resolve the current git branch from `pane_current_path` cheaply (reading `.git/HEAD` / worktree gitdirs without spawning a `git` subprocess per poll) and surface it in discovery and both sidebars.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Agent discovery resolves `git_branch` from `pane_current_path` without spawning a `git` subprocess per poll, handling standard repos, git worktrees, detached HEAD, and non-git directories gracefully
- [ ] #2 `jeesh list --json` exposes optional `git_branch`, and both TUI and Web UI sidebars surface it cleanly alongside project metadata when present
- [ ] #3 Unit tests cover standard repo, worktree, detached HEAD, and non-git directory branch resolution
<!-- AC:END -->
