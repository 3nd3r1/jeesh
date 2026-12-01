---
id: TASK-20
title: Add `jeesh web` HTTP API and live SSE stream over the core engine
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T08:34:00Z'
updated_date: '2026-12-01T11:10:00Z'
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
- [x] #1 `jeesh web` subcommand starts a local server defaulting to `127.0.0.1:7777` with configurable `--host` and `--port`
- [x] #2 JSON API endpoints expose live agents, pane ANSI capture, tmux sessions, prompt/control-key sending, and agent window spawning
- [x] #3 Server-Sent Events endpoint streams live agent list and preview updates to connected browsers
- [x] #4 Unit and isolated-tmux integration tests cover API endpoints and error handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `Command::Web { host, port }` (default `127.0.0.1:7777`, `--host`, `--port`) to src/cli.rs and wire it in src/main.rs.
2. Implement a dependency-free HTTP/1.1 + JSON + SSE server in src/web/mod.rs (exported from src/lib.rs) over the shared core engine (`TmuxClient`, `StateStore`, `discover_agents`) supporting:
   - `GET /` (placeholder HTML in TASK-20, full SPA in TASK-21)
   - `GET /api/agents`
   - `GET /api/sessions`
   - `GET /api/panes/<pane_id>/capture` (with optional `?lines=N` and URL percent-decoding for `%2537` -> `%37`)
   - `POST /api/panes/<pane_id>/send` (`{ "message" }` or `{ "key" }`)
   - `POST /api/spawn` (`{ "session", "agent" }`)
   - `GET /api/events` (SSE streaming `agents` and optional `preview` events with change detection and clean disconnect)
3. Add unit tests for HTTP request parsing, URL percent-decoding, and routing, plus isolated-tmux integration tests in tests/web_api.rs covering all endpoints, SSE streaming, and error handling.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added `jeesh web [--host <addr>] [--port <port>]` (default 127.0.0.1:7777) with a zero-dependency HTTP/1.1 + JSON + SSE server in src/web/mod.rs over the shared core engine. Exposes GET /, GET /api/agents, GET /api/sessions, GET /api/panes/<id>/capture, POST /api/panes/<id>/send, POST /api/spawn, and GET /api/events SSE streaming agents and multi-pane previews. Verified with unit tests and isolated-tmux integration tests in tests/web_api.rs (102 passing tests via make check).
<!-- SECTION:FINAL_SUMMARY:END -->
