---
id: TASK-46
title: Auto-publish to crates.io in release workflow and update README Cargo install
status: Done
assignee:
  - '@agy'
created_date: '2026-12-07T15:28:00Z'
updated_date: '2026-12-07T15:28:00Z'
labels:
  - chore
  - docs
dependencies: []
priority: medium
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh is now published on crates.io, but .github/workflows/release.yml only creates GitHub Releases, so crates.io will drift behind on future releases, and README.md still tells Cargo users to install from git. Wire crates.io Trusted Publishing (OIDC) into release.yml and switch README.md to cargo install jeesh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 release.yml includes a crates.io publish job using rust-lang/crates-io-auth-action@v1 with id-token: write and cargo publish --locked
- [x] #2 README.md Cargo install section uses cargo install jeesh
- [x] #3 AGENTS.md release notes mention crates.io publishing
- [x] #4 Exact crates.io Trusted Publishing settings for the user are documented
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add publish-crates job to .github/workflows/release.yml using rust-lang/crates-io-auth-action@v1 (OIDC). 2. Switch README.md Cargo install to cargo install jeesh. 3. Document crates.io publishing in AGENTS.md and record exact crates.io Trusted Publishing settings for the user.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
One-time setup required on crates.io (https://crates.io/crates/jeesh/settings -> Trusted Publishing -> Add):
- Publisher: GitHub
- Repository owner: 3nd3r1
- Repository name: jeesh
- Workflow filename: release.yml
- Environment: (leave blank)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added publish-crates job to .github/workflows/release.yml using crates.io Trusted Publishing (rust-lang/crates-io-auth-action@v1 + cargo publish --locked), switched README.md Cargo install to cargo install jeesh, and updated AGENTS.md. No code or Cargo.toml changes, so pushing does not trigger an extra release.
<!-- SECTION:FINAL_SUMMARY:END -->
