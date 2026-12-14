# jeesh Agent Setup Guide

You are configuring `jeesh` (a tmux-native console for Claude Code and Antigravity CLI) on the user's machine. Follow these steps carefully, adapt to the user's dotfiles/system setup (plain files, NixOS / Home Manager, chezmoi, stow, etc.), and ask only when a destructive or ambiguous choice is required.

## 1. Check existing environment

Before editing anything, inspect:
- Whether `jeesh` is already installed (`which jeesh && jeesh --version`).
- Whether tmux is installed and where its config lives (`~/.tmux.conf`, `~/.config/tmux/tmux.conf`, or a dotfiles repo).
- Whether `~/.claude/settings.json` and `~/.gemini/config/hooks.json` exist, and whether they are regular files or symlinks (`ls -la ~/.claude/settings.json ~/.gemini/config/hooks.json ~/.tmux.conf`).
- If any of those files are symlinks into `/nix/store/` or a dotfiles repo (e.g. `~/dotfiles`), edit the **source** files in the dotfiles/Nix repo instead of trying to overwrite read-only symlinks.

## 2. Install `jeesh` (if not already installed)

Pick the method that matches the user's machine:

- **NixOS / Home Manager**: add `jeesh.url = "github:3nd3r1/jeesh";` to the user's flake inputs and install `inputs.jeesh.packages.${pkgs.system}.default`.
- **Linux / macOS (prebuilt binary)**:
  ```sh
  curl -fsSL https://raw.githubusercontent.com/3nd3r1/jeesh/main/install.sh | sh
  ```
  Ensure `~/.local/bin` is on `PATH`.
- **From source with Cargo**:
  ```sh
  cargo install --git https://github.com/3nd3r1/jeesh
  ```

## 3. Configure agent status hooks

If `~/.claude/settings.json` and `~/.gemini/config/hooks.json` are regular writable files, simply run:

```sh
jeesh init
```

(Use `jeesh init --dry-run` first if you want to preview changes, or `--no-notify` to disable desktop notifications.)

If either file is managed by Nix / Home Manager / dotfiles, merge the following hooks into the user's source config **without removing existing settings or hooks**:

### Claude Code (`~/.claude/settings.json`)

```json
{
  "hooks": {
    "UserPromptSubmit": [
      { "hooks": [{ "type": "command", "command": "jeesh hook UserPromptSubmit" }] }
    ],
    "PreToolUse": [
      { "hooks": [{ "type": "command", "command": "jeesh hook PreToolUse" }] }
    ],
    "Notification": [
      { "hooks": [{ "type": "command", "command": "jeesh hook Notification --notify" }] }
    ],
    "Stop": [
      { "hooks": [{ "type": "command", "command": "jeesh hook Stop --notify" }] }
    ]
  }
}
```

### Antigravity CLI (`~/.gemini/config/hooks.json`)

```json
{
  "jeesh": {
    "SessionStart": [{ "type": "command", "command": "jeesh hook SessionStart --agent agy" }],
    "PreInvocation": [{ "type": "command", "command": "jeesh hook PreInvocation --agent agy" }],
    "PostToolUse": [
      {
        "matcher": "*",
        "hooks": [{ "type": "command", "command": "jeesh hook PostToolUse --agent agy" }]
      }
    ],
    "Stop": [{ "type": "command", "command": "jeesh hook Stop --agent agy --notify" }]
  }
}
```

## 4. Add the tmux popup keybinding

Add this binding to the user's tmux config (do **not** touch global `status-*` options or user tmux hooks; if `bind a` conflicts with an existing binding, pick a non-conflicting key and tell the user):

```tmux
bind a display-popup -E -B -w 90% -h 85% "jeesh"
```

Reload tmux if a server is running (e.g. `tmux source-file ~/.tmux.conf`), or rebuild Home Manager / NixOS if managed declaratively.

## 5. Optional preferences (`~/.config/jeesh/config.toml`)

Only create this if the user asks to customize defaults:

```toml
sort = "recent"      # "recent" (default) or "project"
preview_lines = 500  # scrollback lines captured for preview scrolling
notify = false       # enable desktop notifications for jeesh hook by default
```

## 6. Verify the setup

1. Run `jeesh --version` and `jeesh list` to confirm `jeesh` runs cleanly.
2. Run `jeesh init --dry-run` — both Claude Code and Antigravity CLI should report `already configured` (or `ok`).
3. Confirm the tmux binding is loaded (`tmux list-keys | grep jeesh`).
4. Report what was changed and tell the user to press `prefix + a` inside tmux to open `jeesh`.
