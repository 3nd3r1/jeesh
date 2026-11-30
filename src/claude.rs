//! Loader for live Claude Code session metadata (`~/.claude/sessions/*.json`).
//!
//! Per decision-2, v1 reads session metadata files only and skips `.jsonl` transcripts.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::state::validate_pane_id;

/// Optional environment variable overriding `~/.claude/sessions` (useful for tests).
pub const CLAUDE_SESSIONS_DIR_ENV: &str = "JEESH_CLAUDE_SESSIONS_DIR";

/// Parsed metadata from `~/.claude/sessions/<pid>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeSession {
    pub pid: u32,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(rename = "startedAt", default)]
    pub started_at: Option<u64>,
    #[serde(default)]
    pub tmux: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(rename = "updatedAt", default)]
    pub updated_at: Option<u64>,
}

impl ClaudeSession {
    /// Extract the `%<digits>` pane ID from the `tmux` field (e.g. `"keyboard:@11.%37"` -> `"%37"`).
    #[must_use]
    pub fn tmux_pane_id(&self) -> Option<&str> {
        let raw = self.tmux.as_deref()?.trim();
        let candidate = raw
            .rsplit_once('.')
            .map(|(_, tail)| tail)
            .or_else(|| raw.rsplit_once(':').map(|(_, tail)| tail))
            .unwrap_or(raw);
        validate_pane_id(candidate).ok()?;
        Some(candidate)
    }

    fn recency_key(&self) -> (u64, u64) {
        (self.updated_at.unwrap_or(0), self.started_at.unwrap_or(0))
    }
}

/// Resolve the default Claude sessions directory (`$JEESH_CLAUDE_SESSIONS_DIR` or `$HOME/.claude/sessions`).
#[must_use]
pub fn default_sessions_dir() -> PathBuf {
    if let Ok(override_dir) = std::env::var(CLAUDE_SESSIONS_DIR_ENV)
        && !override_dir.trim().is_empty()
    {
        return PathBuf::from(override_dir);
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".claude").join("sessions");
    }
    PathBuf::from(".claude").join("sessions")
}

/// Load all valid `*.json` session files from `dir`.
///
/// Gracefully skips missing directories, `.key` files, and malformed JSON files.
pub fn load_sessions(dir: &Path) -> Result<Vec<ClaudeSession>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };

    let mut sessions = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(session) = serde_json::from_str::<ClaudeSession>(&raw) {
            sessions.push(session);
        }
    }

    Ok(sessions)
}

/// Lookup index matching Claude sessions to discovered tmux panes.
#[derive(Debug, Default)]
pub struct ClaudeSessionIndex {
    by_pane: HashMap<String, ClaudeSession>,
    by_pid: HashMap<u32, ClaudeSession>,
}

impl ClaudeSessionIndex {
    /// Load and index Claude sessions from `dir`.
    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        Ok(Self::from_sessions(load_sessions(dir)?))
    }

    /// Build an index from an in-memory slice/vec of sessions.
    #[must_use]
    pub fn from_sessions(sessions: Vec<ClaudeSession>) -> Self {
        let mut by_pane: HashMap<String, ClaudeSession> = HashMap::new();
        let mut by_pid: HashMap<u32, ClaudeSession> = HashMap::new();

        for session in sessions {
            if let Some(pane_id) = session.tmux_pane_id() {
                let replace = by_pane
                    .get(pane_id)
                    .is_none_or(|existing| session.recency_key() >= existing.recency_key());
                if replace {
                    by_pane.insert(pane_id.to_string(), session.clone());
                }
            }
            by_pid.insert(session.pid, session);
        }

        Self { by_pane, by_pid }
    }

    /// Match a tmux pane by its `%<pane_id>` first, falling back to `pane_pid`.
    #[must_use]
    pub fn match_pane(&self, pane_id: &str, pane_pid: u32) -> Option<&ClaudeSession> {
        self.by_pane
            .get(pane_id)
            .or_else(|| self.by_pid.get(&pane_pid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "jeesh-claude-test-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn extracts_tmux_pane_id_from_session_field() {
        let make = |tmux: Option<&str>| ClaudeSession {
            pid: 1,
            session_id: "s1".to_string(),
            cwd: None,
            name: None,
            started_at: None,
            tmux: tmux.map(ToOwned::to_owned),
            agent: None,
            updated_at: None,
        };

        assert_eq!(make(Some("keyboard:@11.%37")).tmux_pane_id(), Some("%37"));
        assert_eq!(make(Some("jeesh:%4")).tmux_pane_id(), Some("%4"));
        assert_eq!(make(Some("%9")).tmux_pane_id(), Some("%9"));
        assert_eq!(make(Some("invalid")).tmux_pane_id(), None);
        assert_eq!(make(None).tmux_pane_id(), None);
    }

    #[test]
    fn loads_valid_json_and_ignores_keys_corrupt_and_missing_dirs() {
        let missing = std::env::temp_dir().join("jeesh-claude-missing-dir-does-not-exist");
        assert!(load_sessions(&missing).unwrap().is_empty());

        let dir = temp_dir("load");
        fs::write(
            dir.join("161184.json"),
            r#"{
                "pid": 161184,
                "sessionId": "043b7cf2-5523-4e5d-bb91-ad33eca95972",
                "cwd": "/home/ender/coding/keyboard",
                "startedAt": 1796028425321,
                "tmux": "keyboard:@11.%37",
                "name": "keyboard-6c",
                "agent": "cmo",
                "updatedAt": 1796028783550
            }"#,
        )
        .unwrap();
        fs::write(dir.join("161184.secret.key"), "not json").unwrap();
        fs::write(dir.join("corrupt.json"), "{broken json").unwrap();

        let sessions = load_sessions(&dir).unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].pid, 161184);
        assert_eq!(sessions[0].name.as_deref(), Some("keyboard-6c"));
        assert_eq!(sessions[0].agent.as_deref(), Some("cmo"));
        assert_eq!(sessions[0].tmux_pane_id(), Some("%37"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn matches_by_pane_id_first_then_pid_fallback() {
        let older = ClaudeSession {
            pid: 100,
            session_id: "old".to_string(),
            cwd: None,
            name: Some("old-name".to_string()),
            started_at: Some(10),
            tmux: Some("work:@1.%12".to_string()),
            agent: None,
            updated_at: Some(20),
        };
        let newer = ClaudeSession {
            pid: 200,
            session_id: "new".to_string(),
            cwd: None,
            name: Some("new-name".to_string()),
            started_at: Some(30),
            tmux: Some("work:@1.%12".to_string()),
            agent: Some("cto".to_string()),
            updated_at: Some(40),
        };
        let pid_only = ClaudeSession {
            pid: 777,
            session_id: "pid-only".to_string(),
            cwd: None,
            name: Some("fallback".to_string()),
            started_at: Some(50),
            tmux: None,
            agent: None,
            updated_at: None,
        };

        let index = ClaudeSessionIndex::from_sessions(vec![older, newer, pid_only]);

        // Pane %12 has pane_pid 9999 (e.g. zsh), but matches `newer` via tmux pane ID.
        let matched = index.match_pane("%12", 9999).unwrap();
        assert_eq!(matched.session_id, "new");
        assert_eq!(matched.name.as_deref(), Some("new-name"));

        // Pane %50 has no tmux field match, falls back to pid 777.
        let fallback = index.match_pane("%50", 777).unwrap();
        assert_eq!(fallback.session_id, "pid-only");

        assert!(index.match_pane("%99", 1234).is_none());
    }
}
