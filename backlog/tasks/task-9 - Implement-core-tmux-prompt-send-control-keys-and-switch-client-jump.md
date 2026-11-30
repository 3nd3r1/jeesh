---
id: TASK-9
title: Implement core tmux prompt send, control keys, and switch-client jump
status: To Do
assignee: []
created_date: '2026-11-30T12:54:00Z'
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
- [ ] #1 `TmuxClient` implements `send_prompt(pane_id, text)` using `load-buffer -b jeesh -`, `paste-buffer -d -p -b jeesh -t <pane_id>`, and `send-keys -t <pane_id> Enter`, leaving no leftover `jeesh` paste buffer behind
- [ ] #2 `TmuxClient` implements `send_key(pane_id, key)` and typed `ControlKey` (`Enter`, `Escape`, `C-c`, `Up`, `Down`) via `tmux send-keys -t <pane_id> <key>`, plus `jump_to_pane(pane_id)` via `tmux switch-client -t <pane_id>`
- [ ] #3 All send/jump operations validate `pane_id` before spawning tmux and reject empty key names or empty prompts cleanly
- [ ] #4 Unit tests verify exact tmux command argument construction for buffer load, bracketed paste, send-keys, and switch-client, and isolated tmux integration tests verify multiline/quoted prompt delivery, bracketed paste, buffer cleanup, and control key delivery
<!-- AC:END -->
