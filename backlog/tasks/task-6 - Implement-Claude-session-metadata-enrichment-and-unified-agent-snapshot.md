---
id: TASK-6
title: Implement Claude session metadata enrichment and unified agent snapshot
status: To Do
assignee: []
created_date: '2026-11-30T08:54:00Z'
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
- [ ] #1 Claude session loader reads `~/.claude/sessions/*.json` (ignoring `.key` files, malformed JSON, and missing directories) and matches sessions to Claude panes via the `tmux` field `%<pane_id>` suffix with `pid` fallback
- [ ] #2 Unified `AgentInstance` merges tmux pane info, optional Claude session metadata (`session_id`, `session_name`, `started_at`, `agent_role`), and optional hook state (`status`, `status_updated_at`, `message`), defaulting cleanly when hook state is absent
- [ ] #3 Snapshot builder prunes stale hook state files against all live tmux pane IDs and sorts agents deterministically (`waiting` first, then `working`, then `idle`/`unknown`, then session/window/pane)
- [ ] #4 Unit tests cover Claude session JSON parsing, `%<pane_id>` and `pid` matching, corrupt/missing file resilience, enrichment merging, stale pruning, and sorting order
<!-- AC:END -->
