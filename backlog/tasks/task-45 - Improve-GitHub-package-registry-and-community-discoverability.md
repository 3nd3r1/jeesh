---
id: TASK-45
title: Improve GitHub, package registry, and community discoverability
status: Done
assignee:
  - '@agy'
created_date: '2026-12-07T15:19:00Z'
updated_date: '2026-12-07T15:22:00Z'
labels:
  - docs
  - chore
dependencies: []
priority: medium
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
jeesh had no GitHub topics, no custom OpenGraph social preview, incomplete crates.io package metadata in Cargo.toml, and an image-only README title, making it harder to find via GitHub search, package registries, and shared links. Prepare all in-repo discoverability assets and metadata, update GitHub repo metadata, and stage external publishing/community submission copy for user approval.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 GitHub repository topics and description are updated to cover TUI, Web UI, tmux, Claude Code, and Antigravity CLI
- [x] #2 Cargo.toml includes repository, homepage, readme, keywords, and categories, flake.nix meta includes homepage, and cargo package / make check pass
- [x] #3 README.md includes a plain-text heading and searchable summary covering multi-agent tmux popup, TUI + Web UI, and staying a guest in tmux
- [x] #4 A 1280x640 social preview image is generated at docs/assets/social-preview.png and visually verified
- [x] #5 Ready-to-publish next steps (crates.io, nixpkgs, Homebrew) and concise awesome-list / community blurbs are recorded for user execution
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update GitHub repo description alongside topics. 2. Add crates.io metadata to Cargo.toml and homepage to flake.nix. 3. Add plain-text heading and searchable summary to README.md. 4. Generate and visually inspect 1280x640 docs/assets/social-preview.png. 5. Run make check and cargo package check, and record external publishing and awesome-list blurbs in task notes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
External publishing and community next steps (require user action):

1. GitHub Social Preview: upload docs/assets/social-preview.png (1280x640, 170 KB) under Settings -> General -> Social preview.

2. crates.io publish:
   cargo login
   cargo publish --dry-run
   cargo publish

3. Awesome-list one-liner (awesome-claude-code, awesome-tmux, awesome-ratatui, awesome-tuis):
   - [jeesh](https://github.com/3nd3r1/jeesh) - Tmux-native multi-agent TUI and Web UI for viewing, prompting, approving, and spawning Claude Code and Antigravity CLI sessions without nesting PTYs.

4. Short community post (Show HN / r/ClaudeAI / r/tmux / r/rust):
   Title: jeesh: a tmux-native console (popup TUI and Web UI) for Claude Code and Antigravity CLI
   Body: I run several Claude Code and agy sessions across tmux windows and wanted one place to see which ones are working or waiting, read live output, approve prompts, and spawn new windows without replacing tmux or nesting PTYs. jeesh opens as a tmux popup (or local web dashboard via jeesh web), talks to panes only with standard tmux commands, and reads status hooks when configured. Repo and demo GIF: https://github.com/3nd3r1/jeesh

5. nixpkgs / Homebrew: flake.nix already builds with buildRustPackage for all 4 targets; a nixpkgs PR or personal Homebrew tap can wrap the existing GitHub Release tarballs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added 15 GitHub topics and updated the repo description on 3nd3r1/jeesh. Added crates.io metadata and package exclude list to Cargo.toml, added homepage to flake.nix meta, added a plain-text heading and searchable summary to README.md, and generated and visually verified a 1280x640 OpenGraph social preview at docs/assets/social-preview.png. Verified with cargo package --list and make check (fmt, clippy, all unit and isolated tmux tests pass). External publishing commands and community blurbs are recorded in task notes.
<!-- SECTION:FINAL_SUMMARY:END -->
