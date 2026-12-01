---
id: TASK-21
title: Build embedded single-page Web UI for `jeesh web`
status: Done
assignee:
  - '@agy'
created_date: '2026-12-01T08:35:00Z'
updated_date: '2026-12-01T11:13:00Z'
labels:
  - feature
  - web
milestone: m-6
dependencies:
  - TASK-20
priority: high
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide a clean, responsive browser console embedded directly into the `jeesh` binary so users can monitor, prompt, approve, and spawn agents from a browser tab or second monitor with zero external runtime dependencies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Static HTML/CSS/JS assets are embedded in the binary and served at `/` with no Node or build-time external runtime needed to run `jeesh web`
- [x] #2 Sidebar groups live agents by tmux session with `waiting` sorted first and displays status badges
- [x] #3 Main view renders live ANSI-colored pane output with support for both focused single-pane and multi-pane grid viewing
- [x] #4 Users can send prompts, trigger accept/reject/interrupt actions, and spawn new `claude` or `agy` windows in chosen tmux sessions from the browser
- [x] #5 UI handles disconnects, empty agent lists, and API errors cleanly without breaking state
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Build a self-contained, responsive dark-themed SPA in src/web/index.html (embedded via include_str! with zero external CDN or runtime dependencies).
2. Implement:
   - Sidebar with recent-first / project-grouped sort toggle, working/ready/unknown status badges, live connection indicator, and "New Agent" spawn button.
   - Pure-JS ANSI SGR parser (16-color, 256-color, truecolor RGB, bold/dim/italic/underline/inverse, colon & semicolon subparams) rendering crisp terminal output with auto-scroll-to-bottom (pausing when user scrolls up, with a "Jump to live" button).
   - View mode toggle between Focused single-pane view and Multi-pane Grid view (subscribing to SSE `panes=...` for all visible panes!).
   - Prompt composer bar (Enter to send, Shift+Enter for newline), quick control buttons (Accept / Reject / Stop), and Spawn Agent modal querying /api/sessions and posting to /api/spawn.
   - Graceful reconnect banner on SSE disconnect, helpful empty-state view, and non-blocking toast error banners.
3. Verify embedded SPA serving and asset integrity in tests/web_api.rs and run make check.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built the self-contained dark-themed SPA in src/web/index.html embedded directly in the binary via include_str! with zero external runtime or CDN dependencies. Supports recent-first and project-grouped sidebar sorting with working/ready badges, pure-JS ANSI SGR color rendering, Focused single-pane and Multi-pane Grid views, prompt composer, accept/reject/stop controls, Spawn Agent modal, auto-reconnect SSE banner, empty state, and error banners. Verified via make check (102 passing tests).
<!-- SECTION:FINAL_SUMMARY:END -->
