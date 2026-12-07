# jeesh

A tmux-native console (popup TUI + local Web UI + CLI) for viewing, prompting, approving, and spawning running Claude Code and Antigravity CLI (`agy`) instances without touching the existing tmux bar or nesting PTYs.

## Layout

- Core engine (`src/`): `agent.rs` (agent classification), `tmux.rs` (tmux client/command builders), `state.rs` (hook state store & stale pruning), `claude.rs` (Claude session metadata), `discovery.rs` (unified agent snapshot), `hook.rs`, `notify.rs`, `config.rs`, `init.rs`.
- CLI (`src/main.rs`, `src/cli.rs`): TUI default entrypoint plus `init`, `web`, `hook`, `list`, `capture`, and `send`.
- TUI frontend (`src/tui/`): `state.rs` (pure state/reducer), `ui.rs` (Ratatui layout & ANSI preview), `app.rs` (event loop & polling).
- Web frontend (`src/web/`): `mod.rs` (std-only HTTP/JSON/SSE server) and embedded `index.html` SPA.
- `tests/`: isolated tmux socket, CLI, and Web API integration tests.
- `flake.nix`, `shell.nix`, `Makefile`: Nix package output, devShell, and check targets (`make check`).
- `backlog/`: project board, managed with the `backlog` CLI (`tools/bin/backlog`).

## Rules

- Stay a guest in the existing tmux server. Never spawn a competing server or touch global `status-*` options or user tmux hooks (`~/dotfiles/modules/home-manager/shells/lib/tmux/`).
- No PTY-in-PTY nesting. Talk to target panes only via tmux commands (`list-panes`, `capture-pane`, `load-buffer`/`paste-buffer -p`, `send-keys`, `switch-client`, `new-window`).
- Support `claude` and `agy`. Keep discovery extensible to `codex` and `opencode`.
- Hook state lives at `$XDG_RUNTIME_DIR/jeesh/<pane_id>.json` and stale files are pruned when their pane no longer appears in `tmux list-panes -a`.
- Keep code small and readable. Add dependencies only when they save real complexity.
- Package cleanly as a Nix flake with a package output for NixOS / Home Manager.
- Parked / out of scope unless explicitly asked: desktop app (Tauri/GTK), tmux control mode (`tmux -C`) `%output` streaming, and full `codex`/`opencode` adapters.

## Tests

- Unit tests for pane discovery parsing, session/hook state enrichment, stale state pruning, TUI state/rendering, and tmux command construction.
- Integration tests against an isolated tmux socket (`tmux -L jeesh-test-...`) so tests never touch the user's live tmux server.

## Workflow

- Tools come from `nix-shell`, which puts the pinned `backlog` CLI on `PATH`.
- The user owns product direction (goal, milestone order, scope pivots). Bring direction calls as one question with a recommendation.
- Agents own the tasks: create, split, update, and close them without asking. Work the current milestone and build only what it needs.
- When starting a task, set its assignee to the agent doing the work (`@codex`, `@opencode`, `@claude`, or `@agy`).
- Keep docs short and honest about what is real vs planned.
- Commits: `feat:`, `fix:`, `chore:`, `docs:`, `build:`, `test:`, optional scope like `feat(tmux):`. Short lowercase subject, no body, no co-authors or trailers. One logical change per commit.

## Releases

- SemVer (pre-1.0): patch (`0.x.Y`) for fixes and routine updates; minor (`0.X.0`) for new features, CLI commands, config options, or UX/default changes.
- **Automated patch releases**: pushing to `main` with changes under `src/**`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, or `flake.lock` runs `.github/workflows/release.yml`, which bumps the patch version in `Cargo.toml`, refreshes `Cargo.lock`, commits `chore(release): bump version to vX.Y.Z`, tags `vX.Y.Z`, publishes the 4-target GitHub Release (`checksums.txt` + generated notes), and publishes the crate to crates.io via Trusted Publishing (OIDC). Docs/backlog-only pushes and `chore(release):` commits are ignored.
- **Manual minor/major releases**:
  - Either trigger `.github/workflows/release.yml` via `workflow_dispatch` (`gh workflow run release.yml -f bump=minor`), or:
  1. Run `nix-shell --run "make check"` and confirm a clean working tree.
  2. Bump `version` in `Cargo.toml` and refresh `Cargo.lock` (`nix-shell --run "cargo update --workspace"`).
  3. Commit as `chore(release): bump version to vX.Y.Z`.
  4. Create annotated tag: `git tag -a vX.Y.Z -m "vX.Y.Z"`.
  5. Push `main` and tag (`git push origin main vX.Y.Z`).
- **Ownership**: patch releases happen automatically on code pushes to `main`. Agents do not trigger minor/major releases on their own; when a milestone or user-facing feature set finishes, flag it to the user and offer to run `gh workflow run release.yml -f bump=minor`.
- To update the locally installed Nix binary, run `nix flake update jeesh` in `~/dotfiles` and rebuild.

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
