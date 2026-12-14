//! Automated hook setup for `jeesh init`.
//!
//! Safely and idempotently merges `jeesh` hooks into Claude Code
//! (`~/.claude/settings.json`) and Antigravity CLI (`~/.gemini/config/hooks.json`),
//! while detecting read-only or Nix/Home-Manager symlinks without failing.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::{Error, Result};

/// Raw GitHub URL for the agent-ready setup guide.
pub const AGENT_SETUP_URL: &str =
    "https://raw.githubusercontent.com/3nd3r1/jeesh/main/docs/agent-setup.md";

/// Recommended tmux keybinding for launching `jeesh` in a popup.
pub const TMUX_POPUP_BINDING: &str = r#"bind a display-popup -E -B -w 90% -h 85% "jeesh""#;

/// Options controlling `jeesh init` behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitOptions {
    pub dry_run: bool,
    pub notify: bool,
}

impl Default for InitOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            notify: true,
        }
    }
}

/// Outcome for a single hook config target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetOutcome {
    Created,
    Updated,
    AlreadyConfigured,
    DryRunCreate(String),
    DryRunUpdate(String),
    ManagedReadOnly { reason: String, snippet: String },
}

/// Per-target result returned by [`run_init_in_home`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetResult {
    pub label: &'static str,
    pub path: PathBuf,
    pub outcome: TargetOutcome,
}

/// Resolve the user's home directory from `$HOME`.
pub fn default_home_dir() -> Result<PathBuf> {
    std::env::var("HOME")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| Error::Parse("HOME environment variable is not set".to_string()))
}

/// Run `jeesh init` against the Claude Code and `agy` hook config files under `home`.
pub fn run_init_in_home(home: &Path, options: InitOptions) -> Result<Vec<TargetResult>> {
    let claude_path = home.join(".claude").join("settings.json");
    let agy_path = home.join(".gemini").join("config").join("hooks.json");

    let claude = apply_target(
        "Claude Code",
        &claude_path,
        options,
        merge_claude_settings,
        claude_snippet_json(options.notify),
    )?;
    let agy = apply_target(
        "Antigravity CLI (agy)",
        &agy_path,
        options,
        merge_agy_hooks,
        agy_snippet_json(options.notify),
    )?;

    Ok(vec![claude, agy])
}

/// Build the standalone Claude Code hooks snippet (for read-only / Nix configs).
#[must_use]
pub fn claude_snippet_json(notify: bool) -> String {
    let (value, _) = merge_claude_settings(None, notify).expect("empty claude merge is valid");
    format_pretty_json(&value)
}

/// Build the standalone `agy` hooks snippet (for read-only / Nix configs).
#[must_use]
pub fn agy_snippet_json(notify: bool) -> String {
    let (value, _) = merge_agy_hooks(None, notify).expect("empty agy merge is valid");
    format_pretty_json(&value)
}

/// Idempotently merge `jeesh` hooks into a Claude Code `settings.json` object.
///
/// Returns `(merged_value, changed)`. Preserves all unrelated settings and user hooks.
pub fn merge_claude_settings(existing: Option<&Value>, notify: bool) -> Result<(Value, bool)> {
    let mut root = match existing {
        None => Map::new(),
        Some(Value::Object(map)) => map.clone(),
        Some(_) => {
            return Err(Error::Parse(
                "Claude settings.json root must be a JSON object".to_string(),
            ));
        }
    };

    let hooks_entry = root
        .entry("hooks".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    let hooks_obj = hooks_entry.as_object_mut().ok_or_else(|| {
        Error::Parse("Claude settings.json `hooks` field must be a JSON object".to_string())
    })?;

    let notify_suffix = if notify { " --notify" } else { "" };
    let desired = [
        (
            "UserPromptSubmit",
            "jeesh hook UserPromptSubmit".to_string(),
        ),
        ("PreToolUse", "jeesh hook PreToolUse".to_string()),
        (
            "Notification",
            format!("jeesh hook Notification{notify_suffix}"),
        ),
        ("Stop", format!("jeesh hook Stop{notify_suffix}")),
    ];

    let mut changed = false;
    for (event, command) in desired {
        let entry = hooks_obj
            .entry(event.to_string())
            .or_insert_with(|| Value::Array(Vec::new()));
        let list = entry.as_array_mut().ok_or_else(|| {
            Error::Parse(format!(
                "Claude settings.json `hooks.{event}` must be a JSON array"
            ))
        })?;

        if !claude_event_has_jeesh_hook(list) {
            list.push(json!({
                "hooks": [
                    {
                        "type": "command",
                        "command": command,
                    }
                ]
            }));
            changed = true;
        }
    }

    Ok((Value::Object(root), changed))
}

fn claude_event_has_jeesh_hook(entries: &[Value]) -> bool {
    entries.iter().any(|entry| {
        if let Some(cmd) = entry.get("command").and_then(Value::as_str)
            && is_jeesh_hook_command(cmd)
        {
            return true;
        }
        entry
            .get("hooks")
            .and_then(Value::as_array)
            .is_some_and(|hooks| {
                hooks.iter().any(|hook| {
                    hook.get("command")
                        .and_then(Value::as_str)
                        .is_some_and(is_jeesh_hook_command)
                })
            })
    })
}

fn is_jeesh_hook_command(cmd: &str) -> bool {
    let trimmed = cmd.trim();
    trimmed.starts_with("jeesh hook ") || trimmed.contains("/jeesh hook ")
}

/// Idempotently merge the `jeesh` hook group into an `agy` `hooks.json` object.
///
/// Returns `(merged_value, changed)`. Preserves all unrelated hook groups.
pub fn merge_agy_hooks(existing: Option<&Value>, notify: bool) -> Result<(Value, bool)> {
    let mut root = match existing {
        None => Map::new(),
        Some(Value::Object(map)) => map.clone(),
        Some(_) => {
            return Err(Error::Parse(
                "agy hooks.json root must be a JSON object".to_string(),
            ));
        }
    };

    let stop_cmd = if notify {
        "jeesh hook Stop --agent agy --notify"
    } else {
        "jeesh hook Stop --agent agy"
    };

    let expected_group = json!({
        "SessionStart": [{ "type": "command", "command": "jeesh hook SessionStart --agent agy" }],
        "PreInvocation": [{ "type": "command", "command": "jeesh hook PreInvocation --agent agy" }],
        "PostToolUse": [
            {
                "matcher": "*",
                "hooks": [{ "type": "command", "command": "jeesh hook PostToolUse --agent agy" }]
            }
        ],
        "Stop": [{ "type": "command", "command": stop_cmd }]
    });

    if root.get("jeesh") == Some(&expected_group) {
        return Ok((Value::Object(root), false));
    }

    root.insert("jeesh".to_string(), expected_group);
    Ok((Value::Object(root), true))
}

type HookMerger = fn(Option<&Value>, bool) -> Result<(Value, bool)>;

fn apply_target(
    label: &'static str,
    path: &Path,
    options: InitOptions,
    merger: HookMerger,
    snippet: String,
) -> Result<TargetResult> {
    let existed = fs::symlink_metadata(path).is_ok();

    let existing_value = if existed {
        let raw = fs::read_to_string(path)?;
        if raw.trim().is_empty() {
            None
        } else {
            let parsed: Value = serde_json::from_str(&raw).map_err(|err| {
                Error::Parse(format!("failed to parse {}: {err}", path.display()))
            })?;
            Some(parsed)
        }
    } else {
        None
    };

    let (merged, changed) = merger(existing_value.as_ref(), options.notify)?;
    if !changed {
        return Ok(TargetResult {
            label,
            path: path.to_path_buf(),
            outcome: TargetOutcome::AlreadyConfigured,
        });
    }

    if let Some(reason) = detect_managed_readonly(path) {
        return Ok(TargetResult {
            label,
            path: path.to_path_buf(),
            outcome: TargetOutcome::ManagedReadOnly { reason, snippet },
        });
    }

    let rendered = format_pretty_json(&merged);
    if options.dry_run {
        let outcome = if existed {
            TargetOutcome::DryRunUpdate(rendered)
        } else {
            TargetOutcome::DryRunCreate(rendered)
        };
        return Ok(TargetResult {
            label,
            path: path.to_path_buf(),
            outcome,
        });
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, rendered)?;

    Ok(TargetResult {
        label,
        path: path.to_path_buf(),
        outcome: if existed {
            TargetOutcome::Updated
        } else {
            TargetOutcome::Created
        },
    })
}

fn detect_managed_readonly(path: &Path) -> Option<String> {
    let lmeta = fs::symlink_metadata(path).ok()?;
    if lmeta.file_type().is_symlink() {
        let target = fs::read_link(path).ok();
        let target_str = target
            .as_deref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let is_nix = target_str.contains("/nix/store/");
        let is_readonly = fs::metadata(path)
            .map(|m| m.permissions().readonly())
            .unwrap_or(false);
        if is_nix || is_readonly {
            return Some(format!("managed symlink -> {target_str}"));
        }
    }
    if lmeta.permissions().readonly() {
        return Some("read-only file".to_string());
    }
    None
}

fn format_pretty_json(value: &Value) -> String {
    let mut out = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
    out.push('\n');
    out
}

/// Format a human-friendly summary of `jeesh init` results, including the tmux
/// popup binding and agent-setup prompt when managed/read-only files are detected.
#[must_use]
pub fn format_init_report(results: &[TargetResult], dry_run: bool) -> String {
    let mut out = String::new();
    if dry_run {
        let _ = writeln!(out, "jeesh init (dry run — no files written)\n");
    } else {
        let _ = writeln!(out, "jeesh init\n");
    }

    let mut any_readonly = false;
    for res in results {
        match &res.outcome {
            TargetOutcome::Created => {
                let _ = writeln!(out, "  [created] {} ({})", res.label, res.path.display());
            }
            TargetOutcome::Updated => {
                let _ = writeln!(out, "  [updated] {} ({})", res.label, res.path.display());
            }
            TargetOutcome::AlreadyConfigured => {
                let _ = writeln!(
                    out,
                    "  [ok]      {} already configured ({})",
                    res.label,
                    res.path.display()
                );
            }
            TargetOutcome::DryRunCreate(content) => {
                let _ = writeln!(
                    out,
                    "  [dry-run] would create {} ({}):\n{}",
                    res.label,
                    res.path.display(),
                    indent_block(content, "    ")
                );
            }
            TargetOutcome::DryRunUpdate(content) => {
                let _ = writeln!(
                    out,
                    "  [dry-run] would update {} ({}):\n{}",
                    res.label,
                    res.path.display(),
                    indent_block(content, "    ")
                );
            }
            TargetOutcome::ManagedReadOnly { reason, snippet } => {
                any_readonly = true;
                let _ = writeln!(
                    out,
                    "  [skipped] {} ({} — {reason})",
                    res.label,
                    res.path.display()
                );
                let _ = writeln!(
                    out,
                    "    Add these hooks to your dotfiles/Home Manager config:\n{}",
                    indent_block(snippet, "    ")
                );
            }
        }
    }

    if any_readonly {
        let _ = writeln!(
            out,
            "\nManaged config detected (e.g. Nix / Home Manager). To let your coding agent wire this up for you, paste:\n\n  Follow {AGENT_SETUP_URL} to configure jeesh on this machine."
        );
    }

    let _ = writeln!(out, "\nRecommended tmux popup binding (~/.tmux.conf):\n");
    let _ = writeln!(out, "  {TMUX_POPUP_BINDING}");
    let _ = writeln!(
        out,
        "\nNext steps:\n  1. Add the binding above and reload tmux (`tmux source-file ~/.tmux.conf`).\n  2. Press prefix + a inside tmux to open jeesh."
    );

    out
}

fn indent_block(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|line| format!("{prefix}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_home(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "jeesh-init-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn creates_fresh_configs_and_is_idempotent_on_repeat() {
        let home = temp_home("fresh");
        let first = run_init_in_home(&home, InitOptions::default()).unwrap();
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].outcome, TargetOutcome::Created);
        assert_eq!(first[1].outcome, TargetOutcome::Created);

        let claude_json: Value =
            serde_json::from_str(&fs::read_to_string(&first[0].path).unwrap()).unwrap();
        assert!(claude_json["hooks"]["Stop"].is_array());
        assert!(claude_json["hooks"]["Notification"].is_array());

        let agy_json: Value =
            serde_json::from_str(&fs::read_to_string(&first[1].path).unwrap()).unwrap();
        assert!(agy_json["jeesh"]["Stop"].is_array());

        // Second run must be a no-op.
        let second = run_init_in_home(&home, InitOptions::default()).unwrap();
        assert_eq!(second[0].outcome, TargetOutcome::AlreadyConfigured);
        assert_eq!(second[1].outcome, TargetOutcome::AlreadyConfigured);

        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn merges_into_existing_configs_preserving_user_settings_and_hooks() {
        let home = temp_home("merge");
        let claude_path = home.join(".claude").join("settings.json");
        fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
        fs::write(
            &claude_path,
            serde_json::to_string_pretty(&json!({
                "model": "claude-opus-4-6",
                "hooks": {
                    "Stop": [{ "hooks": [{ "type": "command", "command": "my-custom-hook" }] }]
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let agy_path = home.join(".gemini").join("config").join("hooks.json");
        fs::create_dir_all(agy_path.parent().unwrap()).unwrap();
        fs::write(
            &agy_path,
            serde_json::to_string_pretty(&json!({
                "other_group": { "Stop": [{ "type": "command", "command": "echo hi" }] }
            }))
            .unwrap(),
        )
        .unwrap();

        let results = run_init_in_home(&home, InitOptions::default()).unwrap();
        assert_eq!(results[0].outcome, TargetOutcome::Updated);
        assert_eq!(results[1].outcome, TargetOutcome::Updated);

        let claude: Value =
            serde_json::from_str(&fs::read_to_string(&claude_path).unwrap()).unwrap();
        assert_eq!(claude["model"], "claude-opus-4-6");
        let stop_hooks = claude["hooks"]["Stop"].as_array().unwrap();
        assert_eq!(stop_hooks.len(), 2);
        assert_eq!(stop_hooks[0]["hooks"][0]["command"], "my-custom-hook");
        assert_eq!(
            stop_hooks[1]["hooks"][0]["command"],
            "jeesh hook Stop --notify"
        );

        let agy: Value = serde_json::from_str(&fs::read_to_string(&agy_path).unwrap()).unwrap();
        assert!(agy["other_group"]["Stop"].is_array());
        assert!(agy["jeesh"]["PreInvocation"].is_array());

        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn dry_run_previews_changes_without_writing_files() {
        let home = temp_home("dry-run");
        let results = run_init_in_home(
            &home,
            InitOptions {
                dry_run: true,
                notify: false,
            },
        )
        .unwrap();
        assert!(matches!(results[0].outcome, TargetOutcome::DryRunCreate(_)));
        assert!(matches!(results[1].outcome, TargetOutcome::DryRunCreate(_)));
        assert!(!results[0].path.exists());
        assert!(!results[1].path.exists());

        let report = format_init_report(&results, true);
        assert!(report.contains("dry run"));
        assert!(report.contains(TMUX_POPUP_BINDING));

        let _ = fs::remove_dir_all(&home);
    }

    #[cfg(unix)]
    #[test]
    fn detects_readonly_and_symlink_managed_configs_without_failing() {
        use std::os::unix::fs::PermissionsExt;

        let home = temp_home("readonly");
        let claude_path = home.join(".claude").join("settings.json");
        fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
        fs::write(&claude_path, "{}\n").unwrap();
        fs::set_permissions(&claude_path, fs::Permissions::from_mode(0o444)).unwrap();

        let target_file = home.join("managed-hooks.json");
        fs::write(&target_file, "{}\n").unwrap();
        fs::set_permissions(&target_file, fs::Permissions::from_mode(0o444)).unwrap();
        let agy_path = home.join(".gemini").join("config").join("hooks.json");
        fs::create_dir_all(agy_path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target_file, &agy_path).unwrap();

        let results = run_init_in_home(&home, InitOptions::default()).unwrap();
        assert!(matches!(
            results[0].outcome,
            TargetOutcome::ManagedReadOnly { .. }
        ));
        assert!(matches!(
            results[1].outcome,
            TargetOutcome::ManagedReadOnly { .. }
        ));

        let report = format_init_report(&results, false);
        assert!(report.contains("[skipped]"));
        assert!(report.contains(AGENT_SETUP_URL));
        assert!(report.contains(TMUX_POPUP_BINDING));

        // Restore write bit so cleanup succeeds cleanly.
        let _ = fs::set_permissions(&claude_path, fs::Permissions::from_mode(0o644));
        let _ = fs::set_permissions(&target_file, fs::Permissions::from_mode(0o644));
        let _ = fs::remove_dir_all(&home);
    }
}
