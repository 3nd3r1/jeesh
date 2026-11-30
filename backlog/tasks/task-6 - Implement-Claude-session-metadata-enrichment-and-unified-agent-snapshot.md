---
id: TASK-6
title: Implement Claude session metadata enrichment and unified agent snapshot
status: Done
assignee:
  - '@agy'
created_date: '2026-11-30T08:54:00Z'
updated_date: '2026-11-30T09:01:00Z'
labels:
  - rust
  - core
  - claude
milestone: m-1
dependencies:
  - TASK-4
  - TASK-5
references:
  - project.md
  - backlog/docs/doc-1 - Direction.md
  - >-
    backlog/decisions/decision-2 -
    Skip-Claude-JSONL-transcript-parsing-in-v1-use-tmux-session-files-and-hooks-only.md
priority: high
type: feature
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Raw tmux pane metadata lacks Claude session names/IDs and live hook status. Combining discovered tmux panes with `~/.claude/sessions/*.json` (without parsing JSONL transcripts per decision-2) and `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` produces the unified enriched agent snapshot used by both `jeesh list --json` and the future TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Claude session loader reads `~/.claude/sessions/*.json` (ignoring `.key` files, malformed JSON, and missing directories) and matches sessions to Claude panes via the `tmux` field `%<pane_id>` suffix with `pid` fallback
- [x] #2 Unified `AgentInstance` merges tmux pane info, optional Claude session metadata (`session_id`, `session_name`, `started_at`, `agent_role`), and optional hook state (`status`, `status_updated_at`, `message`), defaulting cleanly when hook state is absent
- [x] #3 Snapshot builder prunes stale hook state files against all live tmux pane IDs and sorts agents deterministically (`waiting` first, then `working`, then `idle`/`unknown`, then session/window/pane)
- [x] #4 Unit tests cover Claude session JSON parsing, `%<pane_id>` and `pid` matching, corrupt/missing file resilience, enrichment merging, stale pruning, and sorting order
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create `src/claude.rs` implementing `ClaudeSession` parsing for `~/.claude/sessions/*.json` (ignoring `.key` files, malformed JSON, and missing dirs), `%<pane_id>` extraction from the `tmux` field, and `ClaudeSessionIndex` matching by pane ID with `pid` fallback.
2. Create `src/discovery.rs` implementing `AgentInstance`, pure `enrich_and_sort` merging tmux panes + Claude sessions + hook states (defaulting absent hook status to `unknown`), deterministic sorting (`waiting` -> `working` -> `idle` -> `unknown`, then tmux session/window/numeric pane ID), and `discover_agents` which prunes stale hook state against all live tmux pane IDs.
3. Add unit tests covering Claude session parsing, `%<pane_id>` and `pid` matching, corrupt/missing file resilience, enrichment merging, stale pruning, and sorting order.
4. Run `make fmt` and `make check` inside `nix-shell`.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added `src/claude.rs` (`ClaudeSession`, `ClaudeSessionIndex`, resilient loader ignoring `.key`/corrupt/missing files, `tmux` `%<pane_id>` matching with `pid` fallback) and `src/discovery.rs` (`AgentInstance`, pure `enrich_and_sort`, `discover_agents` with stale hook pruning against all live tmux pane IDs). Verified with `nix-shell --run 'make fmt && make check'` (40/40 tests pass, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented Claude session metadata enrichment (`src/claude.rs`) and unified agent discovery snapshots (`src/discovery.rs`). Combines tmux panes, `~/.claude/sessions/*.json` (matching by `%<pane_id>` with `pid` fallback), and runtime hook state while pruning stale state files and sorting deterministically (`waiting` first). Verified with 40 passing tests.
<!-- SECTION:FINAL_SUMMARY:END -->
