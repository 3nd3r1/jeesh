//! Structured conversation transcript loader for Claude Code `.jsonl` files.
//!
//! Used by `jeesh web` to render a scrollable Chat view alongside live tmux
//! terminal capture without replacing or nesting the underlying tmux pane.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::Result;

/// Optional environment variable overriding `~/.claude/projects` (useful for tests).
pub const CLAUDE_PROJECTS_DIR_ENV: &str = "JEESH_CLAUDE_PROJECTS_DIR";

/// Default maximum number of recent chat turns returned by the web API.
pub const DEFAULT_MAX_MESSAGES: usize = 120;

/// Compact summary of a single tool invocation inside an assistant turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatToolCall {
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub summary: String,
}

/// Normalized user or assistant message extracted from a `.jsonl` transcript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ChatToolCall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Resolve the default Claude projects directory (`$JEESH_CLAUDE_PROJECTS_DIR` or `$HOME/.claude/projects`).
#[must_use]
pub fn default_claude_projects_dir() -> PathBuf {
    if let Ok(override_dir) = std::env::var(CLAUDE_PROJECTS_DIR_ENV)
        && !override_dir.trim().is_empty()
    {
        return PathBuf::from(override_dir);
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".claude").join("projects");
    }
    PathBuf::from(".claude").join("projects")
}

/// Locate a Claude Code `<session_id>.jsonl` transcript under `projects_dir`.
///
/// Checks the encoded-CWD directory first, then scans direct child directories
/// so differing path-encoding rules never break lookup.
#[must_use]
pub fn find_claude_transcript(projects_dir: &Path, cwd: &str, session_id: &str) -> Option<PathBuf> {
    let trimmed = session_id.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
    {
        return None;
    }

    let filename = format!("{trimmed}.jsonl");
    if !cwd.trim().is_empty() {
        let encoded = encode_claude_project_dir(cwd);
        let direct = projects_dir.join(encoded).join(&filename);
        if direct.is_file() {
            return Some(direct);
        }
    }

    let entries = fs::read_dir(projects_dir).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path().join(&filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn encode_claude_project_dir(cwd: &str) -> String {
    cwd.chars()
        .map(|ch| match ch {
            '/' | '\\' | '.' => '-',
            other => other,
        })
        .collect()
}

/// Read and parse a Claude Code `.jsonl` transcript file from disk.
pub fn load_claude_transcript(path: &Path, max_messages: usize) -> Result<Vec<ChatMessage>> {
    let raw = fs::read_to_string(path)?;
    Ok(parse_claude_transcript(&raw, max_messages))
}

/// Parse Claude Code `.jsonl` content into normalized user/assistant chat turns.
#[must_use]
pub fn parse_claude_transcript(raw: &str, max_messages: usize) -> Vec<ChatMessage> {
    let mut messages: Vec<ChatMessage> = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };

        if entry
            .get("isSidechain")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }

        let Some(entry_type) = entry.get("type").and_then(Value::as_str) else {
            continue;
        };
        let timestamp = entry
            .get("timestamp")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);

        match entry_type {
            "user" => {
                let text = extract_user_text(&entry);
                if text.is_empty() {
                    continue;
                }
                messages.push(ChatMessage {
                    role: "user".to_string(),
                    text,
                    tools: Vec::new(),
                    timestamp,
                });
            }
            "assistant" => {
                let (text, tools) = extract_assistant_parts(&entry);
                if text.is_empty() && tools.is_empty() {
                    continue;
                }
                if let Some(last) = messages.last_mut()
                    && last.role == "assistant"
                {
                    if !text.is_empty() {
                        if !last.text.is_empty() {
                            last.text.push_str("\n\n");
                        }
                        last.text.push_str(&text);
                    }
                    last.tools.extend(tools);
                    if timestamp.is_some() {
                        last.timestamp = timestamp;
                    }
                } else {
                    messages.push(ChatMessage {
                        role: "assistant".to_string(),
                        text,
                        tools,
                        timestamp,
                    });
                }
            }
            _ => {}
        }
    }

    if max_messages > 0 && messages.len() > max_messages {
        let start = messages.len() - max_messages;
        messages.drain(..start);
    }

    messages
}

fn extract_user_text(entry: &Value) -> String {
    let Some(content) = entry.pointer("/message/content") else {
        return String::new();
    };
    let text = match content {
        Value::String(s) => s.trim().to_string(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|block| {
                if block.get("type").and_then(Value::as_str) == Some("text") {
                    block.get("text").and_then(Value::as_str).map(str::trim)
                } else {
                    None
                }
            })
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n"),
        _ => String::new(),
    };

    // Skip Claude Code's internal command-wrapper meta-messages.
    if text.starts_with("<local-command-caveat>")
        || text.starts_with("<local-command-stdout>")
        || text.starts_with("<command-name>")
    {
        return String::new();
    }
    text
}

fn extract_assistant_parts(entry: &Value) -> (String, Vec<ChatToolCall>) {
    let Some(content) = entry.pointer("/message/content") else {
        return (String::new(), Vec::new());
    };

    match content {
        Value::String(s) => (s.trim().to_string(), Vec::new()),
        Value::Array(blocks) => {
            let mut texts = Vec::new();
            let mut tools = Vec::new();
            for block in blocks {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(t) = block.get("text").and_then(Value::as_str) {
                            let trimmed = t.trim();
                            if !trimmed.is_empty() {
                                texts.push(trimmed.to_string());
                            }
                        }
                    }
                    Some("tool_use") => {
                        let name = block
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("tool")
                            .to_string();
                        let summary = summarize_tool_input(block.get("input"));
                        tools.push(ChatToolCall { name, summary });
                    }
                    _ => {}
                }
            }
            (texts.join("\n\n"), tools)
        }
        _ => (String::new(), Vec::new()),
    }
}

fn summarize_tool_input(input: Option<&Value>) -> String {
    let Some(obj) = input.and_then(Value::as_object) else {
        return String::new();
    };
    let candidate = obj
        .get("description")
        .or_else(|| obj.get("command"))
        .or_else(|| obj.get("file_path"))
        .or_else(|| obj.get("path"))
        .or_else(|| obj.get("pattern"))
        .or_else(|| obj.get("query"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .trim();

    if candidate.chars().count() > 80 {
        let mut s: String = candidate.chars().take(79).collect();
        s.push('…');
        s
    } else {
        candidate.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_claude_jsonl_merging_assistant_turns_and_skipping_tool_results() {
        let raw = r#"
{"type":"mode","mode":"normal"}
{"type":"user","timestamp":"2026-12-01T10:00:00Z","message":{"role":"user","content":"Fix the sorting bug"}}
{"type":"assistant","timestamp":"2026-12-01T10:00:01Z","message":{"role":"assistant","content":[{"type":"thinking","thinking":"hmm"}]}}
{"type":"assistant","timestamp":"2026-12-01T10:00:02Z","message":{"role":"assistant","content":[{"type":"tool_use","name":"Read","input":{"file_path":"src/discovery.rs"}}]}}
{"type":"user","timestamp":"2026-12-01T10:00:03Z","message":{"role":"user","content":[{"type":"tool_result","content":"file contents..."}]}}
{"type":"assistant","timestamp":"2026-12-01T10:00:04Z","message":{"role":"assistant","content":[{"type":"text","text":"Fixed `last_activity_at` in `src/discovery.rs`."}]}}
{"type":"user","isSidechain":true,"message":{"role":"user","content":"sidechain noise"}}
{"type":"user","message":{"role":"user","content":"<local-command-caveat>ignore</local-command-caveat>"}}
"#;

        let msgs = parse_claude_transcript(raw, 50);
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].role, "user");
        assert_eq!(msgs[0].text, "Fix the sorting bug");
        assert!(msgs[0].tools.is_empty());

        assert_eq!(msgs[1].role, "assistant");
        assert_eq!(
            msgs[1].text,
            "Fixed `last_activity_at` in `src/discovery.rs`."
        );
        assert_eq!(msgs[1].tools.len(), 1);
        assert_eq!(msgs[1].tools[0].name, "Read");
        assert_eq!(msgs[1].tools[0].summary, "src/discovery.rs");
    }

    #[test]
    fn locates_transcript_by_encoded_cwd_or_fallback_scan_and_rejects_traversal() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let root = std::env::temp_dir().join(format!(
            "jeesh-transcript-test-{}-{nanos}",
            std::process::id()
        ));
        let proj = root.join("-home-ender-coding-jeesh");
        fs::create_dir_all(&proj).unwrap();
        let file = proj.join("sess-123.jsonl");
        fs::write(&file, "{}\n").unwrap();

        assert_eq!(
            find_claude_transcript(&root, "/home/ender/coding/jeesh", "sess-123"),
            Some(file.clone())
        );
        assert_eq!(
            find_claude_transcript(&root, "/different/cwd", "sess-123"),
            Some(file)
        );
        assert_eq!(
            find_claude_transcript(&root, "/home/ender/coding/jeesh", "../escape"),
            None
        );

        let _ = fs::remove_dir_all(&root);
    }
}
