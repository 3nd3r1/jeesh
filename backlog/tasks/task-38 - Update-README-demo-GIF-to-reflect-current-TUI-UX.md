---
id: TASK-38
title: Update README demo GIF to reflect current TUI UX
status: To Do
assignee: []
created_date: '2026-12-03T07:59:00Z'
updated_date: '2026-12-03T13:15:00Z'
labels: []
milestone: m-8
dependencies: []
priority: medium
type: docs
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The current `docs/assets/demo.gif` was recorded before recent UX updates (recent-first default ordering with inline project labels, `s` sort toggle, simplified `ready`/`working` status badges, and preview scrolling). Re-record `docs/assets/demo.gif` from the updated `demo/run.sh` so the README accurately reflects the current TUI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `docs/assets/demo.gif` showcases the current TUI layout (recent-first default, `s` sort toggle, `ready`/`working` status badges, live ANSI preview, prompt send, full-width toggle, and spawn modal)
- [x] #2 `README.md` alt text and demo description match the updated GIF
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `demo/run.sh` to prefer the local repo binary (`target/debug/jeesh` or `target/release/jeesh`) over a globally installed `jeesh`, isolate `JEESH_CONFIG` so user config does not alter the demo defaults, and give the mock panes distinct timestamps so recent-first ordering is deterministic.
2. Create a reproducible VHS tape (`demo/demo.tape`) showcasing recent-first ordering, `ready`/`working` badges, `s` sort toggle, live ANSI preview, prompt send (`i`), `Tab` full-width toggle, and `N` spawn modal.
3. Render `docs/assets/demo.gif` via `nix-shell -p vhs` and visually inspect the generated frames.
4. Update `README.md` GIF alt text to match the current UX and run `make check`.
<!-- SECTION:PLAN:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @agy
created: 2026-12-03T13:15:00Z

---

Coming back to this after upcoming UI changes. Replaced the broken mock GIF with a real claude + agy tmux popup recording (d8f01e8) and deleted the old mock demo/run.sh and demo/demo.tape. Next pass needs to be simpler and easier to follow (less going on at once) and clearly show jumping to a pane with 'o'.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated `demo/run.sh` (prefer local repo binary, isolate `JEESH_CONFIG`, set `web-checkout` pane title and per-session demo project directories), added a reproducible VHS script (`demo/demo.tape`), re-rendered `docs/assets/demo.gif` (369 KB, 1180x640, Catppuccin Mocha), visually verified extracted frames, and updated the GIF alt text in `README.md`.
<!-- SECTION:FINAL_SUMMARY:END -->
