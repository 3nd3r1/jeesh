---
id: TASK-33
title: Add multiline prompt input and prompt history
status: To Do
assignee: []
created_date: '2026-12-03T07:53:00Z'
labels: []
milestone: m-8
dependencies: []
priority: medium
type: enhancement
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The backend already sends prompts with bracketed paste (`paste-buffer -p`), which preserves newlines, but the TUI prompt bar is single-line with no history. Add multiline authoring and recall of recent prompts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Users can enter multiline prompts (or open `$EDITOR`) and send them intact via bracketed paste
- [ ] #2 Users can cycle through recent prompts in the prompt bar
<!-- AC:END -->
