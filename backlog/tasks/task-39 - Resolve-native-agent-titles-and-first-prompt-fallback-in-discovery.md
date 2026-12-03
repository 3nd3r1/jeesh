---
id: TASK-39
title: Resolve native agent titles and first-prompt fallback in discovery
status: To Do
assignee: []
created_date: '2026-12-03T11:26:00Z'
updated_date: '2026-12-03T12:23:00Z'
labels: []
milestone: m-9
dependencies: []
references:
  - src/hook.rs
  - src/state.rs
  - src/discovery.rs
  - Cargo.toml
  - flake.nix
priority: high
type: enhancement
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Sidebar labels currently fall back to raw tmux coordinates (like jeesh:5), leak the machine hostname (bean) when a pane sets no OSC title, and hide Claude Code AI pane titles behind auto-generated session_name slugs. Both agy (via ~/.gemini/antigravity-cli/conversation_summaries.db) and Claude Code (via pane_title) already generate concise conversation titles locally, and hook payloads already carry conversationId and user prompts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `jeesh hook` persists `conversation_id` and a stable `first_prompt` (set once on the first user prompt and not overwritten by tool or follow-up events) in `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` without breaking existing state files
- [ ] #2 `agy` panes resolve their conversation title from `~/.gemini/antigravity-cli/conversation_summaries.db` (read-only) using `conversation_id`, degrading gracefully if the database is missing, locked, or unreadable
- [ ] #3 `claude` panes strip leading status glyphs (`✳●◐○`) from `pane_title`, filter out the machine hostname and bare agent command names (`agy`, `claude`, `agy -c`), and prefer a meaningful `pane_title` over auto-generated `session_name` slugs
- [ ] #4 `AgentInstance` and `jeesh list --json` expose a resolved `display_title` (priority: native AI title -> `first_prompt` -> `cwd` basename) and `project` (`cwd` basename), covered by unit tests
<!-- AC:END -->
