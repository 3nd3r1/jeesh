---
id: TASK-21
title: Build embedded single-page Web UI for `jeesh web`
status: To Do
assignee: []
created_date: '2026-12-01T08:35:00Z'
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
- [ ] #1 Static HTML/CSS/JS assets are embedded in the binary and served at `/` with no Node or build-time external runtime needed to run `jeesh web`
- [ ] #2 Sidebar groups live agents by tmux session with `waiting` sorted first and displays status badges
- [ ] #3 Main view renders live ANSI-colored pane output with support for both focused single-pane and multi-pane grid viewing
- [ ] #4 Users can send prompts, trigger accept/reject/interrupt actions, and spawn new `claude` or `agy` windows in chosen tmux sessions from the browser
- [ ] #5 UI handles disconnects, empty agent lists, and API errors cleanly without breaking state
<!-- AC:END -->
