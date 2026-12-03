---
id: TASK-44
title: Automate patch releases via GitHub Actions on code changes
status: To Do
assignee: []
created_date: '2026-12-03T11:31:00Z'
labels: []
dependencies: []
references:
  - .github/workflows/release.yml
  - Cargo.toml
  - AGENTS.md
priority: medium
type: chore
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Manually bumping `Cargo.toml`, refreshing `Cargo.lock`, tagging, and pushing for small fixes adds unnecessary friction. Automate patch releases (`0.x.Y` -> `0.x.(Y+1)`) in GitHub Actions whenever code or packaging changes land on `main`, while keeping bigger minor/major releases manual.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 GitHub Actions automatically runs on pushes to `main` touching code or packaging paths (`src/**`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`), ignoring docs/backlog-only pushes and `chore(release):` commits
- [ ] #2 When code changes exist since the latest `v*` tag, the workflow bumps the patch version in `Cargo.toml`, refreshes `Cargo.lock`, commits `chore(release): bump version to vX.Y.Z`, tags and pushes `vX.Y.Z`, and publishes the 4-target GitHub Release without requiring a custom PAT
- [ ] #3 Workflow concurrency prevents overlapping or racing auto-releases on back-to-back pushes
- [ ] #4 Manual minor/major releases continue to work via `v*` tag pushes (and optional `workflow_dispatch`), and `AGENTS.md` release instructions are updated to reflect the automated patch flow
<!-- AC:END -->
