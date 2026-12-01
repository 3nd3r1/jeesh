---
id: TASK-20
title: Add `jeesh web` HTTP API and live SSE stream over the core engine
status: To Do
assignee: []
created_date: '2026-12-01T08:34:00Z'
labels:
  - feature
  - web
milestone: m-6
dependencies: []
priority: high
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users who want a browser dashboard alongside the tmux popup need a local HTTP backend served directly from the `jeesh` binary using the shared core engine, without introducing a separate daemon or runtime.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh web` subcommand starts a local server defaulting to `127.0.0.1:7777` with configurable `--host` and `--port`
- [ ] #2 JSON API endpoints expose live agents, pane ANSI capture, tmux sessions, prompt/control-key sending, and agent window spawning
- [ ] #3 Server-Sent Events endpoint streams live agent list and preview updates to connected browsers
- [ ] #4 Unit and isolated-tmux integration tests cover API endpoints and error handling
<!-- AC:END -->
