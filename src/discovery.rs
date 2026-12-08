//! Unified agent discovery snapshot combining tmux panes, Claude session metadata,
//! and hook runtime state.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::agent::{AgentKind, PaneInfo};
use crate::agy::{default_summaries_db_path, load_conversation_titles};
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
    #[serde(default)]
    pub project: String,
    pub title: String,
    #[serde(default)]
    pub display_title: String,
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
        if !self.display_title.trim().is_empty() {
            return &self.display_title;
        }
        if !self.project.trim().is_empty() {
            return &self.project;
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

/// Derive a concise project name from a pane's working directory (`cwd` basename),
/// falling back to the tmux session name when `cwd` has no usable final component.
#[must_use]
pub fn project_from_cwd(cwd: &str, fallback_session: &str) -> String {
    let trimmed = cwd.trim().trim_end_matches('/');
    if let Some(name) = Path::new(trimmed).file_name().and_then(|s| s.to_str())
        && !name.is_empty()
    {
        return name.to_string();
    }
    fallback_session.to_string()
}

/// Clean a raw tmux `pane_title` by stripping leading agent status glyphs (`✳●◐○`)
/// and filtering out machine hostnames and bare agent command names.
#[must_use]
pub fn clean_pane_title(raw: &str, agent: AgentKind, hostname: Option<&str>) -> Option<String> {
    let cleaned = raw
        .trim_start_matches(['✳', '●', '◐', '○', ' ', '\t'])
        .trim();
    if cleaned.is_empty() {
        return None;
    }

    let lower = cleaned.to_ascii_lowercase();
    if lower == agent.as_str()
        || matches!(
            lower.as_str(),
            "agy" | "claude" | "agy -c" | "claude -c" | "claude --continue" | "claude code"
        )
    {
        return None;
    }

    if let Some(host) = hostname.map(str::trim).filter(|h| !h.is_empty()) {
        let short_host = host.split('.').next().unwrap_or(host);
        if cleaned.eq_ignore_ascii_case(host) || cleaned.eq_ignore_ascii_case(short_host) {
            return None;
        }
    }

    Some(cleaned.to_string())
}

pub fn local_hostname() -> Option<&'static str> {
    static HOSTNAME: OnceLock<Option<String>> = OnceLock::new();
    HOSTNAME
        .get_or_init(|| {
            if let Ok(raw) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
                let trimmed = raw.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
            std::env::var("HOSTNAME")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .as_deref()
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

    let agy_conv_ids: Vec<&str> = all_panes
        .iter()
        .filter(|pane| pane.agent == Some(AgentKind::Agy))
        .filter_map(|pane| hook_states.get(&pane.pane_id))
        .filter_map(|state| state.conversation_id.as_deref())
        .collect();
    let agy_titles = load_conversation_titles(&default_summaries_db_path(), agy_conv_ids);

    Ok(enrich_and_sort_with_titles(
        all_panes,
        &hook_states,
        &claude_index,
        &agy_titles,
        local_hostname(),
    ))
}

/// Pure enrichment and deterministic sorting of discovered tmux panes.
#[must_use]
pub fn enrich_and_sort(
    panes: Vec<PaneInfo>,
    hook_states: &HashMap<String, HookState>,
    claude_index: &ClaudeSessionIndex,
) -> Vec<AgentInstance> {
    enrich_and_sort_with_titles(
        panes,
        hook_states,
        claude_index,
        &HashMap::new(),
        local_hostname(),
    )
}

/// Pure enrichment with explicit `agy` conversation titles and hostname for deterministic testing.
#[must_use]
pub fn enrich_and_sort_with_titles(
    panes: Vec<PaneInfo>,
    hook_states: &HashMap<String, HookState>,
    claude_index: &ClaudeSessionIndex,
    agy_titles: &HashMap<String, String>,
    hostname: Option<&str>,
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

            let project = project_from_cwd(&pane.cwd, &pane.session_name);
            let native_title = match agent {
                AgentKind::Agy => hook
                    .and_then(|h| h.conversation_id.as_deref())
                    .and_then(|id| agy_titles.get(id))
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty()),
                AgentKind::Claude => clean_pane_title(&pane.title, agent, hostname),
            };
            let first_prompt = hook
                .and_then(|h| h.first_prompt.as_deref())
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(ToOwned::to_owned);
            let display_title = native_title
                .or(first_prompt)
                .unwrap_or_else(|| project.clone());

            Some(AgentInstance {
                pane_id: pane.pane_id,
                agent,
                status,
                tmux_session: pane.session_name,
                window_index: pane.window_index,
                window_name: pane.window_name,
                command: pane.command,
                cwd: pane.cwd,
                project,
                title: pane.title,
                display_title,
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
                conversation_id: None,
                first_prompt: None,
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
                conversation_id: None,
                first_prompt: None,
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
                conversation_id: None,
                first_prompt: None,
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

        // Enriched Claude session fields on %37: meaningful pane_title ("cmo") beats session_name slug.
        assert_eq!(agents[0].status, AgentStatus::Waiting);
        assert_eq!(agents[0].session_id.as_deref(), Some("sess-37"));
        assert_eq!(agents[0].session_name.as_deref(), Some("keyboard-6c"));
        assert_eq!(agents[0].agent_role.as_deref(), Some("cmo"));
        assert_eq!(agents[0].started_at, Some(1796028425321));
        assert_eq!(agents[0].status_updated_at, Some(200));
        assert_eq!(agents[0].message.as_deref(), Some("Approve command?"));
        assert_eq!(agents[0].project, "keyboard");
        assert_eq!(agents[0].display_title, "cmo");
        assert_eq!(agents[0].display_name(), "cmo");

        // Missing hook state defaults cleanly to Unknown, falling back to cwd basename.
        assert_eq!(agents[3].pane_id, "%5");
        assert_eq!(agents[3].status, AgentStatus::Unknown);
        assert_eq!(agents[3].status_updated_at, None);
        assert_eq!(agents[3].message, None);
        assert_eq!(agents[3].project, "dotfiles");
        assert_eq!(agents[3].display_title, "dotfiles");
        assert_eq!(agents[3].display_name(), "dotfiles");
    }

    #[test]
    fn resolves_display_title_priority_and_filters_hostname_and_bare_commands() {
        let mut agy_titled = pane("%1", "work", 1, "agy", "bean", 1001);
        agy_titled.cwd = "/home/ender/coding/jeesh".to_string();

        let mut agy_prompt_fallback = pane("%2", "work", 2, "agy", "agy -c", 1002);
        agy_prompt_fallback.cwd = "/home/ender/coding/dotfiles/".to_string();

        let mut claude_glyph = pane("%3", "work", 3, "claude", "◐ Fix sidebar titles", 1003);
        claude_glyph.cwd = "/home/ender/coding/kubin".to_string();

        let mut claude_hostname = pane("%4", "work", 4, "claude", "bean", 1004);
        claude_hostname.cwd = "/home/ender/coding/keyboard".to_string();

        let mut claude_bare = pane("%5", "work", 5, "claude", "✳ claude", 1005);
        claude_bare.cwd = "/home/ender/coding/notes".to_string();

        let mut hooks = HashMap::new();
        hooks.insert(
            "%1".to_string(),
            HookState {
                pane: "%1".to_string(),
                agent: Some(AgentKind::Agy),
                status: AgentStatus::Working,
                updated_at: 100,
                message: None,
                conversation_id: Some("conv-1".to_string()),
                first_prompt: Some("First prompt should lose to AI title".to_string()),
            },
        );
        hooks.insert(
            "%2".to_string(),
            HookState {
                pane: "%2".to_string(),
                agent: Some(AgentKind::Agy),
                status: AgentStatus::Idle,
                updated_at: 100,
                message: None,
                conversation_id: Some("conv-missing".to_string()),
                first_prompt: Some("Update tmux bindings".to_string()),
            },
        );
        hooks.insert(
            "%4".to_string(),
            HookState {
                pane: "%4".to_string(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Idle,
                updated_at: 100,
                message: None,
                conversation_id: None,
                first_prompt: Some("Tune keymap layers".to_string()),
            },
        );

        let mut agy_titles = HashMap::new();
        agy_titles.insert("conv-1".to_string(), "Automate Patch Releases".to_string());

        let agents = enrich_and_sort_with_titles(
            vec![
                agy_titled,
                agy_prompt_fallback,
                claude_glyph,
                claude_hostname,
                claude_bare,
            ],
            &hooks,
            &ClaudeSessionIndex::default(),
            &agy_titles,
            Some("bean.local"),
        );

        let by_id: HashMap<&str, &AgentInstance> =
            agents.iter().map(|a| (a.pane_id.as_str(), a)).collect();

        assert_eq!(by_id["%1"].display_title, "Automate Patch Releases");
        assert_eq!(by_id["%1"].project, "jeesh");

        assert_eq!(by_id["%2"].display_title, "Update tmux bindings");
        assert_eq!(by_id["%2"].project, "dotfiles");

        assert_eq!(by_id["%3"].display_title, "Fix sidebar titles");
        assert_eq!(by_id["%3"].project, "kubin");

        assert_eq!(by_id["%4"].display_title, "Tune keymap layers");
        assert_eq!(by_id["%4"].project, "keyboard");

        assert_eq!(by_id["%5"].display_title, "notes");
        assert_eq!(by_id["%5"].project, "notes");

        // JSON output includes display_title and project.
        let json = serde_json::to_value(by_id["%1"]).unwrap();
        assert_eq!(json["display_title"], "Automate Patch Releases");
        assert_eq!(json["project"], "jeesh");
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
