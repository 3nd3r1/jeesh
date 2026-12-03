---
id: TASK-44
title: Automate patch releases via GitHub Actions on code changes
status: Done
assignee:
  - '@agy'
created_date: '2026-12-03T11:31:00Z'
updated_date: '2026-12-03T13:17:00Z'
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
- [x] #1 GitHub Actions automatically runs on pushes to `main` touching code or packaging paths (`src/**`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`), ignoring docs/backlog-only pushes and `chore(release):` commits
- [x] #2 When code changes exist since the latest `v*` tag, the workflow bumps the patch version in `Cargo.toml`, refreshes `Cargo.lock`, commits `chore(release): bump version to vX.Y.Z`, tags and pushes `vX.Y.Z`, and publishes the 4-target GitHub Release without requiring a custom PAT
- [x] #3 Workflow concurrency prevents overlapping or racing auto-releases on back-to-back pushes
- [x] #4 Manual minor/major releases continue to work via `v*` tag pushes (and optional `workflow_dispatch`), and `AGENTS.md` release instructions are updated to reflect the automated patch flow
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update .github/workflows/release.yml with push (main + code/packaging paths, v* tags) and workflow_dispatch triggers, top-level release concurrency (cancel-in-progress: false), and a prepare -> build -> publish pipeline.
2. In prepare, pass through v* tag pushes directly; for main pushes and workflow_dispatch, check out latest main, skip chore(release): commits, already-tagged HEADs, or pushes with no code/packaging diff since the latest v* tag, otherwise bump Cargo.toml, refresh Cargo.lock with cargo update --workspace, commit, tag, and push atomically using GITHUB_TOKEN.
3. Update build and publish jobs to check out and publish using prepare job outputs (ref and tag) across all 4 targets.
4. Update AGENTS.md Releases section to document automated patch releases and manual minor/major releases.
5. Validate workflow YAML and bump logic locally, commit and push, and trigger a live workflow_dispatch run to verify the automated release end-to-end.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live verification caught two pre-existing workflow issues that were fixed as well: retired macos-14 runner (switched to macos-latest) and missing --repo flag on gh release create without a git checkout. Run 47113770315 succeeded end-to-end and published v0.3.4 with all 4 tarballs and checksums.txt.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Automated patch releases in .github/workflows/release.yml with a prepare -> build -> publish pipeline using GITHUB_TOKEN, top-level release concurrency (cancel-in-progress: false), path filtering on main (src/**, Cargo.toml, Cargo.lock, flake.nix, flake.lock), chore(release):/already-tagged skip guards, v* tag pass-through, and workflow_dispatch (patch/minor/major). Also fixed retired macos-14 runners (macos-latest) and missing --repo flag on gh release create, and updated AGENTS.md. Verified end-to-end via live GitHub Actions run 47113770315 publishing v0.3.4.
<!-- SECTION:FINAL_SUMMARY:END -->
