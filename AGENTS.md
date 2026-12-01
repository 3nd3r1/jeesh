# jeesh

A tmux-native console for viewing, prompting, and approving running Claude Code and Antigravity CLI (`agy`) instances without touching the existing tmux bar or nesting PTYs. Read `project.md` and the direction (`backlog doc view doc-1`) first.

## Layout

No application code exists yet. Planned layout (starts in `m-0` once the language decision is recorded):

- Core engine: tmux pane discovery, Claude session metadata and hook state enrichment, stale state pruning, `capture-pane` previews, and prompt/approval/jump actions.
- CLI commands: TUI default entrypoint plus `hook`, `list --json`, `capture`, and `send`.
- TUI frontend: popup-friendly list, live ANSI preview, and prompt bar.
- Nix flake: package output and devShell so `jeesh` can be pulled into `~/dotfiles`.
- `backlog/`: project board, managed with the `backlog` CLI.
- `tools/`: repo tooling (`tools/bin/backlog`).

## Rules

- Stay a guest in the existing tmux server. Never spawn a competing server or touch global `status-*` options or user tmux hooks (`~/dotfiles/modules/home-manager/shells/lib/tmux/`).
- No PTY-in-PTY nesting. Talk to target panes only via tmux commands (`list-panes`, `capture-pane`, `load-buffer`/`paste-buffer -p`, `send-keys`, `switch-client`, `new-window`).
- Support `claude` and `agy` from day one. Keep discovery extensible to `codex` and `opencode`.
- Hook state lives at `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` and stale files are pruned when their pane no longer appears in `tmux list-panes -a`.
- Keep code small and readable. Add dependencies only when they save real complexity.
- Package cleanly as a Nix flake with a package output for NixOS / Home Manager.
- Do not build parked items from `doc-1` (desktop app, tmux control mode streaming) unless asked.

## Tests

- Unit tests for pane discovery parsing, session/hook state enrichment, stale state pruning, and tmux command construction.
- Integration tests against an isolated tmux socket (`tmux -L jeesh-test`) so tests never touch the user's live tmux server.

## Workflow

- Tools come from `nix-shell`, which puts the pinned `backlog` CLI on `PATH`.
- The user owns the direction (`doc-1`): the goal, milestone order, and pivots. Only the user edits `doc-1`. Bring them only direction calls, as one question with a recommendation, and record each answer with `backlog decision create`.
- Agents own the tasks: create, split, update, and close them without asking. Work the current milestone and build only what it needs.
- When starting a task, set its assignee to the agent doing the work (`@codex`, `@opencode`, `@claude`, or `@agy`).
- Keep docs short and honest about what is real vs planned.
- Commits: `feat:`, `fix:`, `chore:`, `docs:`, `build:`, `test:`, optional scope like `feat(tmux):`. Short lowercase subject, no body, no co-authors or trailers. One logical change per commit.

## Releases

- Cut releases at milestone boundaries or after meaningful user-facing fixes (don't tag every commit).
- SemVer (pre-1.0): bump patch (`0.x.Y`) for bug fixes only; bump minor (`0.X.0`) for new features, CLI commands, config options, or UX/default changes.
- Release steps:
  1. Run `nix-shell --run "make check"` and confirm a clean working tree.
  2. Bump `version` in `Cargo.toml` and refresh `Cargo.lock` (`nix-shell --run "cargo check"`).
  3. Commit as `chore(release): bump version to vX.Y.Z`.
  4. Create annotated tag: `git tag -a vX.Y.Z -m "vX.Y.Z"`.
  5. Push `main` and tag (`git push origin main vX.Y.Z`) — `.github/workflows/release.yml` builds Linux/macOS binaries, `checksums.txt`, and publishes the GitHub Release with generated notes.
  6. To update the locally installed Nix binary, run `nix flake update jeesh` in `~/dotfiles` and rebuild.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.55.3 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
