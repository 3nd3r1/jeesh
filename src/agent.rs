//! Agent classification and raw tmux pane metadata types.

use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Supported coding agent CLIs discovered in tmux panes.
///
/// Kept as a small enum so future agents (`codex`, `opencode`) can be added
/// in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentKind {
    Claude,
    Agy,
}

impl AgentKind {
    /// Classify a tmux `pane_current_command` into a supported agent.
    #[must_use]
    pub fn from_command(command: &str) -> Option<Self> {
        let trimmed = command.trim();
        if trimmed.is_empty() {
            return None;
        }
        let binary = Path::new(trimmed)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(trimmed);
        Self::from_name(binary)
    }

    /// Parse an agent name (case-insensitive).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "claude" | "claude-code" => Some(Self::Claude),
            "agy" | "antigravity" => Some(Self::Agy),
            _ => None,
        }
    }

    /// Canonical lowercase identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Agy => "agy",
        }
    }
}

impl fmt::Display for AgentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Raw pane metadata returned by `tmux list-panes -a`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneInfo {
    pub pane_id: String,
    pub session_name: String,
    pub window_index: u32,
    pub window_name: String,
    pub command: String,
    pub cwd: String,
    pub title: String,
    pub pid: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_activity: Option<u64>,
    #[serde(default)]
    pub alternate_screen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentKind>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_supported_agents_and_ignores_other_commands() {
        assert_eq!(AgentKind::from_command("claude"), Some(AgentKind::Claude));
        assert_eq!(
            AgentKind::from_command("/usr/local/bin/claude"),
            Some(AgentKind::Claude)
        );
        assert_eq!(AgentKind::from_command("agy"), Some(AgentKind::Agy));
        assert_eq!(AgentKind::from_command("AGY"), Some(AgentKind::Agy));

        assert_eq!(AgentKind::from_command("zsh"), None);
        assert_eq!(AgentKind::from_command("lazygit"), None);
        assert_eq!(AgentKind::from_command("npm"), None);
        assert_eq!(AgentKind::from_command(""), None);
    }

    #[test]
    fn serializes_agent_kind_as_lowercase_json() {
        assert_eq!(
            serde_json::to_string(&AgentKind::Claude).unwrap(),
            "\"claude\""
        );
        assert_eq!(serde_json::to_string(&AgentKind::Agy).unwrap(), "\"agy\"");
    }
}
