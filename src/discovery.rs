//! Unified agent discovery snapshot combining tmux panes, Claude session metadata,
//! and hook runtime state.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::agent::{AgentKind, PaneInfo};
use crate::claude::{ClaudeSessionIndex, default_sessions_dir};
use crate::state::{AgentStatus, HookState, StateStore};
use crate::tmux::TmuxClient;

/// Enriched live agent instance exposed by `jeesh list --json` and the TUI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentInstance {
    pub pane_id: String,
    pub agent: AgentKind,
    pub status: AgentStatus,
    pub tmux_session: String,
    pub window_index: u32,
    pub window_name: String,
    pub command: String,
    pub cwd: String,
    pub title: String,
    pub pid: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_activity: Option<u64>,
    #[serde(default)]
    pub alternate_screen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl AgentInstance {
    /// Best human-readable label for list/TUI display.
    #[must_use]
    pub fn display_name(&self) -> &str {
        if let Some(name) = self.session_name.as_deref()
            && !name.trim().is_empty()
        {
            return name;
        }
        if !self.title.trim().is_empty() {
            return &self.title;
        }
        &self.window_name
    }

    /// Most recent activity timestamp in Unix seconds.
    ///
    /// Prefers hook `status_updated_at` (which stays stable across idle terminal
    /// redraws and cursor blinks), falling back to Claude `started_at` and finally
    /// tmux `window_activity` only when neither is available.
    #[must_use]
    pub fn last_activity_at(&self) -> Option<u64> {
        self.status_updated_at
            .or(self.started_at)
            .or(self.window_activity)
            .map(normalize_unix_secs)
    }
}

fn normalize_unix_secs(ts: u64) -> u64 {
    if ts >= 1_000_000_000_000 {
        ts / 1000
    } else {
        ts
    }
}

/// Discover live agents using ambient tmux, default runtime hook state store,
/// and `~/.claude/sessions`, pruning stale hook state files along the way.
pub fn discover_default_agents() -> Result<Vec<AgentInstance>> {
    let tmux = TmuxClient::ambient();
    let store = StateStore::default_runtime();
    let claude_dir = default_sessions_dir();
    discover_agents(&tmux, &store, &claude_dir)
}

/// Discover live agents using explicit tmux client, hook state store, and Claude sessions dir.
///
/// Prunes stale `<pane_id>.json` files against all live tmux pane IDs before reading hook states.
pub fn discover_agents(
    tmux: &TmuxClient,
    state_store: &StateStore,
    claude_sessions_dir: &Path,
) -> Result<Vec<AgentInstance>> {
    let all_panes = tmux.list_panes()?;
    let live_pane_ids: HashSet<String> = all_panes.iter().map(|p| p.pane_id.clone()).collect();
    state_store.prune_stale(&live_pane_ids)?;

    let hook_states = state_store.read_all()?;
    let claude_index = ClaudeSessionIndex::load_from_dir(claude_sessions_dir)?;

    Ok(enrich_and_sort(all_panes, &hook_states, &claude_index))
}

/// Pure enrichment and deterministic sorting of discovered tmux panes.
#[must_use]
pub fn enrich_and_sort(
    panes: Vec<PaneInfo>,
    hook_states: &HashMap<String, HookState>,
    claude_index: &ClaudeSessionIndex,
) -> Vec<AgentInstance> {
    let mut instances: Vec<AgentInstance> = panes
        .into_iter()
        .filter_map(|pane| {
            let agent = pane.agent?;
            let hook = hook_states.get(&pane.pane_id);
            let claude = if agent == AgentKind::Claude {
                claude_index.match_pane(&pane.pane_id, pane.pid)
            } else {
                None
            };

            let (status, status_updated_at, message) = match hook {
                Some(state) => (state.status, Some(state.updated_at), state.message.clone()),
                None => (AgentStatus::Unknown, None, None),
            };

            Some(AgentInstance {
                pane_id: pane.pane_id,
                agent,
                status,
                tmux_session: pane.session_name,
                window_index: pane.window_index,
                window_name: pane.window_name,
                command: pane.command,
                cwd: pane.cwd,
                title: pane.title,
                pid: pane.pid,
                session_id: claude.map(|s| s.session_id.clone()),
                session_name: claude.and_then(|s| s.name.clone()),
                started_at: claude.and_then(|s| s.started_at),
                agent_role: claude.and_then(|s| s.agent.clone()),
                status_updated_at,
                window_activity: pane.window_activity,
                alternate_screen: pane.alternate_screen,
                message,
            })
        })
        .collect();

    instances.sort_by(|a, b| {
        (
            a.status,
            &a.tmux_session,
            a.window_index,
            pane_numeric_id(&a.pane_id),
            &a.pane_id,
        )
            .cmp(&(
                b.status,
                &b.tmux_session,
                b.window_index,
                pane_numeric_id(&b.pane_id),
                &b.pane_id,
            ))
    });

    instances
}

fn pane_numeric_id(pane_id: &str) -> u64 {
    pane_id
        .strip_prefix('%')
        .and_then(|digits| digits.parse::<u64>().ok())
        .unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::ClaudeSession;

    fn pane(id: &str, session: &str, win: u32, cmd: &str, title: &str, pid: u32) -> PaneInfo {
        PaneInfo {
            pane_id: id.to_string(),
            session_name: session.to_string(),
            window_index: win,
            window_name: "zsh".to_string(),
            command: cmd.to_string(),
            cwd: format!("/home/ender/coding/{session}"),
            title: title.to_string(),
            pid,
            window_activity: None,
            alternate_screen: false,
            agent: AgentKind::from_command(cmd),
        }
    }

    #[test]
    fn merges_claude_sessions_and_hook_states_and_sorts_waiting_first() {
        let panes = vec![
            pane("%10", "jeesh", 4, "agy", "agy", 1000),
            pane("%2", "keyboard", 4, "claude", "✳ cto", 2000),
            pane("%37", "keyboard", 4, "claude", "✳ cmo", 3000),
            pane("%1", "dotfiles", 1, "zsh", "~/dotfiles", 4000),
            pane("%5", "dotfiles", 2, "agy", "agy", 5000),
        ];

        let mut hooks = HashMap::new();
        hooks.insert(
            "%10".to_string(),
            HookState {
                pane: "%10".to_string(),
                agent: Some(AgentKind::Agy),
                status: AgentStatus::Idle,
                updated_at: 100,
                message: None,
            },
        );
        hooks.insert(
            "%37".to_string(),
            HookState {
                pane: "%37".to_string(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Waiting,
                updated_at: 200,
                message: Some("Approve command?".to_string()),
            },
        );
        hooks.insert(
            "%2".to_string(),
            HookState {
                pane: "%2".to_string(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Working,
                updated_at: 150,
                message: Some("tool: Bash".to_string()),
            },
        );

        let claude_index = ClaudeSessionIndex::from_sessions(vec![ClaudeSession {
            pid: 99999,
            session_id: "sess-37".to_string(),
            cwd: Some("/home/ender/coding/keyboard".to_string()),
            name: Some("keyboard-6c".to_string()),
            started_at: Some(1796028425321),
            tmux: Some("keyboard:@11.%37".to_string()),
            agent: Some("cmo".to_string()),
            updated_at: Some(1796028783550),
        }]);

        let agents = enrich_and_sort(panes, &hooks, &claude_index);
        assert_eq!(agents.len(), 4);

        // Order: Waiting (%37) -> Working (%2) -> Idle (%10) -> Unknown (%5)
        let ids: Vec<&str> = agents.iter().map(|a| a.pane_id.as_str()).collect();
        assert_eq!(ids, vec!["%37", "%2", "%10", "%5"]);

        // Enriched Claude session fields on %37.
        assert_eq!(agents[0].status, AgentStatus::Waiting);
        assert_eq!(agents[0].session_id.as_deref(), Some("sess-37"));
        assert_eq!(agents[0].session_name.as_deref(), Some("keyboard-6c"));
        assert_eq!(agents[0].agent_role.as_deref(), Some("cmo"));
        assert_eq!(agents[0].started_at, Some(1796028425321));
        assert_eq!(agents[0].status_updated_at, Some(200));
        assert_eq!(agents[0].message.as_deref(), Some("Approve command?"));
        assert_eq!(agents[0].display_name(), "keyboard-6c");

        // Missing hook state defaults cleanly to Unknown.
        assert_eq!(agents[3].pane_id, "%5");
        assert_eq!(agents[3].status, AgentStatus::Unknown);
        assert_eq!(agents[3].status_updated_at, None);
        assert_eq!(agents[3].message, None);
        assert_eq!(agents[3].display_name(), "agy");
    }

    #[test]
    fn sorts_panes_numerically_within_same_status_and_session() {
        let panes = vec![
            pane("%10", "work", 1, "agy", "ten", 10),
            pane("%2", "work", 1, "agy", "two", 2),
        ];
        let agents = enrich_and_sort(panes, &HashMap::new(), &ClaudeSessionIndex::default());
        let ids: Vec<&str> = agents.iter().map(|a| a.pane_id.as_str()).collect();
        assert_eq!(ids, vec!["%2", "%10"]);
    }
}
