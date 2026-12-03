---
id: TASK-39
title: Resolve native agent titles and first-prompt fallback in discovery
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T11:26:00Z'
updated_date: '2026-12-03T13:37:00Z'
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
- [x] #1 `jeesh hook` persists `conversation_id` and a stable `first_prompt` (set once on the first user prompt and not overwritten by tool or follow-up events) in `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` without breaking existing state files
- [x] #2 `agy` panes resolve their conversation title from `~/.gemini/antigravity-cli/conversation_summaries.db` (read-only) using `conversation_id`, degrading gracefully if the database is missing, locked, or unreadable
- [x] #3 `claude` panes strip leading status glyphs (`✳●◐○`) from `pane_title`, filter out the machine hostname and bare agent command names (`agy`, `claude`, `agy -c`), and prefer a meaningful `pane_title` over auto-generated `session_name` slugs
- [x] #4 `AgentInstance` and `jeesh list --json` expose a resolved `display_title` (priority: native AI title -> `first_prompt` -> `cwd` basename) and `project` (`cwd` basename), covered by unit tests
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add conversation_id and first_prompt optional fields (with serde default) to HookState in src/state.rs, extract them in src/hook.rs, and merge with previous HookState in run_hook so first_prompt is preserved across follow-up/tool events for the same conversation and reset on new conversation_id.
2. Add rusqlite (bundled) to Cargo.toml and create src/agy.rs to look up agy conversation titles read-only from ~/.gemini/antigravity-cli/conversation_summaries.db with graceful degradation when missing/locked/corrupt.
3. Add project (cwd basename) and display_title (native AI title -> first_prompt -> project) fields to AgentInstance in src/discovery.rs, stripping leading status glyphs (✳●◐○) and filtering machine hostname and bare agent command names (agy, claude, agy -c) for Claude pane titles.
4. Add unit tests for hook state persistence/first_prompt stability, SQLite title lookup and graceful degradation, Claude title cleaning/hostname filtering, and display_title/project resolution. Run make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added conversation_id and stable first_prompt persistence in HookState/hook.rs, read-only SQLite lookup in src/agy.rs (rusqlite bundled), and display_title/project resolution in src/discovery.rs with glyph stripping and hostname/command filtering. Verified with make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Resolved native agent conversation titles and cwd project context in discovery: jeesh hook now persists conversation_id and stable first_prompt in per-pane hook state; agy panes look up titles read-only from ~/.gemini/antigravity-cli/conversation_summaries.db with graceful degradation; claude panes strip status glyphs and filter hostnames/bare command names while preferring meaningful pane_title over session_name slugs; AgentInstance and jeesh list --json expose display_title and project. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
