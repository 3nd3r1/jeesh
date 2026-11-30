---
id: TASK-10
title: Wire jeesh send CLI command for prompts, stdin, and control keys
status: To Do
assignee: []
created_date: '2026-11-30T12:54:00Z'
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
- [ ] #1 `jeesh send <pane> <message>...` sends prompt text via bracketed paste + `Enter` and exits 0
- [ ] #2 `jeesh send <pane>` with no message arguments reads prompt text from non-TTY stdin (stripping a single trailing newline if present) and exits non-zero if stdin is a TTY or empty
- [ ] #3 `jeesh send <pane> --key <key>` sends approval/control keys (supporting semantic aliases `accept`/`reject`/`interrupt` as well as tmux key names like `Enter`, `Escape`, `C-c`, `Up`, `Down`) and exits 0
- [ ] #4 End-to-end integration tests against the isolated tmux harness verify inline prompts, multiline piped stdin prompts, `--key` delivery, and invalid/missing pane errors via the `jeesh` binary
<!-- AC:END -->
