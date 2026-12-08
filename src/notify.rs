//! Optional desktop notifications via `notify-send` for background agent hook transitions.

use std::process::{Command, Stdio};

use crate::agent::AgentKind;
use crate::agy::{default_summaries_db_path, load_conversation_titles};
use crate::discovery::{clean_pane_title, local_hostname, project_from_cwd};
use crate::state::{AgentStatus, HookState};
use crate::tmux::PaneActivity;

/// Environment variable that opts into desktop notifications on `jeesh hook`.
pub const NOTIFY_ENV: &str = "JEESH_NOTIFY";

const MAX_ACTION_LEN: usize = 100;
const MAX_TITLE_STANDALONE_LEN: usize = 80;
const MAX_TITLE_INLINE_LEN: usize = 48;

/// Formatted desktop notification ready for `notify-send`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub urgency: &'static str,
    pub summary: String,
    pub body: String,
}

/// Return `true` when notifications are opted in via `--notify` or `JEESH_NOTIFY`.
#[must_use]
pub fn notify_enabled(cli_flag: bool, env_value: Option<&str>) -> bool {
    notify_enabled_with_default(cli_flag, env_value, false)
}

/// Return `true` when notifications are enabled via `--notify`, `JEESH_NOTIFY`,
/// or `config_default` (from `config.toml`), with explicit `JEESH_NOTIFY=0/false/no/off`
/// overriding `config_default`.
#[must_use]
pub fn notify_enabled_with_default(
    cli_flag: bool,
    env_value: Option<&str>,
    config_default: bool,
) -> bool {
    if cli_flag {
        return true;
    }
    match env_value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("1" | "true" | "yes" | "on") => true,
        Some("0" | "false" | "no" | "off") => false,
        _ => config_default,
    }
}

/// Return `true` only on a fresh transition into `Waiting` or `Idle`.
#[must_use]
pub fn should_notify_transition(previous: Option<AgentStatus>, next: AgentStatus) -> bool {
    matches!(next, AgentStatus::Waiting | AgentStatus::Idle) && previous != Some(next)
}

/// Return `true` when the notification should be suppressed because an attached
/// tmux client is already looking directly at the pane.
#[must_use]
pub fn is_suppressed_by_focus(activity: Option<&PaneActivity>) -> bool {
    activity.is_some_and(|a| a.is_active_attached)
}

/// Resolve the best human-readable conversation/task title for a notification.
///
/// Mirrors discovery priority: `agy` conversation summaries DB, cleaned Claude
/// pane title, then persisted `first_prompt` fallback.
#[must_use]
pub fn resolve_notification_title(
    state: &HookState,
    activity: Option<&PaneActivity>,
) -> Option<String> {
    let native = match state.agent {
        Some(AgentKind::Agy) => state.conversation_id.as_deref().and_then(|id| {
            load_conversation_titles(&default_summaries_db_path(), [id])
                .remove(id)
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
        }),
        Some(AgentKind::Claude) => activity
            .and_then(|act| clean_pane_title(&act.pane_title, AgentKind::Claude, local_hostname())),
        None => None,
    };

    native.or_else(|| {
        state
            .first_prompt
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(ToOwned::to_owned)
    })
}

/// Build the title, body, and urgency for a `waiting` or `idle` hook notification.
///
/// Summary omits the redundant `jeesh:` prefix (already sent via `-a jeesh`) and
/// surfaces `<project> · <status>` (falling back to the agent name outside tmux).
/// Body carries any concise non-boilerplate action, the conversation title, and
/// compact `<agent> · <session>:<window>` metadata.
#[must_use]
pub fn build_notification(
    state: &HookState,
    activity: Option<&PaneActivity>,
    title: Option<&str>,
) -> Notification {
    let agent = state.agent.map_or("agent", AgentKind::as_str);
    let urgency = match state.status {
        AgentStatus::Waiting => "normal",
        AgentStatus::Idle | AgentStatus::Working | AgentStatus::Unknown => "low",
    };

    let project = activity.map(|act| project_from_cwd(&act.cwd, &act.session_name));
    let subject = project.as_deref().unwrap_or(agent);

    let distinct_title = title
        .map(first_line_trimmed)
        .filter(|t| !t.is_empty())
        .filter(|t| !t.eq_ignore_ascii_case(subject))
        .filter(|t| !t.eq_ignore_ascii_case(agent));

    let (status_label, action) = match state.status {
        AgentStatus::Waiting => clean_waiting_message(state.message.as_deref()),
        AgentStatus::Idle => (
            "Done",
            clean_idle_message(
                state.message.as_deref(),
                distinct_title,
                state.first_prompt.as_deref(),
            ),
        ),
        AgentStatus::Working | AgentStatus::Unknown => (state.status.as_str(), None),
    };

    let summary = format!("{subject} · {status_label}");
    let meta = match activity {
        Some(act) => format!("{agent} · {}", act.target()),
        None => state.pane.clone(),
    };

    let body = match (action.as_deref(), distinct_title) {
        (Some(msg), Some(t)) => {
            format!(
                "{}\n{} · {meta}",
                truncate_chars(msg, MAX_ACTION_LEN),
                truncate_chars(t, MAX_TITLE_INLINE_LEN),
            )
        }
        (Some(msg), None) => format!("{}\n{meta}", truncate_chars(msg, MAX_ACTION_LEN)),
        (None, Some(t)) => format!("{}\n{meta}", truncate_chars(t, MAX_TITLE_STANDALONE_LEN)),
        (None, None) => meta,
    };

    Notification {
        urgency,
        summary,
        body,
    }
}

fn clean_waiting_message(raw: Option<&str>) -> (&'static str, Option<String>) {
    let Some(msg) = raw.map(first_line_trimmed).filter(|m| !m.is_empty()) else {
        return ("Needs input", None);
    };

    let lower = msg.to_ascii_lowercase();
    if lower == "permission_prompt" {
        return ("Needs approval", None);
    }
    if matches!(
        lower.as_str(),
        "idle_prompt" | "elicitation_dialog" | "auth_success" | "claude is waiting for your input"
    ) {
        return ("Needs input", None);
    }

    for prefix in [
        "claude needs your permission to use ",
        "claude needs your permission to ",
        "tool: ",
    ] {
        if let Some(rest) = strip_prefix_ignore_ascii_case(msg, prefix) {
            let rest = rest.trim();
            if !rest.is_empty() {
                return ("Needs approval", Some(format!("Approve {rest}")));
            }
            return ("Needs approval", None);
        }
    }

    if lower.starts_with("approve ") {
        return ("Needs approval", Some(msg.to_string()));
    }

    ("Needs input", Some(msg.to_string()))
}

fn clean_idle_message(
    raw: Option<&str>,
    distinct_title: Option<&str>,
    first_prompt: Option<&str>,
) -> Option<String> {
    let msg = raw.map(first_line_trimmed).filter(|m| !m.is_empty())?;
    let lower = msg.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "no_tool_call" | "completed" | "end_turn" | "stop" | "done" | "success"
    ) {
        return None;
    }
    if distinct_title.is_some_and(|t| t.eq_ignore_ascii_case(msg)) {
        return None;
    }
    if first_prompt
        .map(first_line_trimmed)
        .is_some_and(|p| p.eq_ignore_ascii_case(msg))
    {
        return None;
    }
    Some(msg.to_string())
}

fn strip_prefix_ignore_ascii_case<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    if input.len() < prefix.len() || !input.is_char_boundary(prefix.len()) {
        return None;
    }
    let (head, tail) = input.split_at(prefix.len());
    if head.eq_ignore_ascii_case(prefix) {
        Some(tail)
    } else {
        None
    }
}

fn first_line_trimmed(input: &str) -> &str {
    input.lines().next().unwrap_or("").trim()
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in input.chars().enumerate() {
        if idx >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// Build the argument vector passed to `notify-send`.
#[must_use]
pub fn notify_send_args(notification: &Notification) -> Vec<String> {
    vec![
        "-a".to_string(),
        "jeesh".to_string(),
        "-u".to_string(),
        notification.urgency.to_string(),
        notification.summary.clone(),
        notification.body.clone(),
    ]
}

/// Build the argument vector passed to `gdbus call` as a fallback when
/// `notify-send` is not installed on `PATH`.
#[must_use]
pub fn gdbus_notify_args(notification: &Notification) -> Vec<String> {
    let urgency_byte = match notification.urgency {
        "low" => 0,
        "critical" => 2,
        _ => 1,
    };
    vec![
        "call".to_string(),
        "--session".to_string(),
        "--dest".to_string(),
        "org.freedesktop.Notifications".to_string(),
        "--object-path".to_string(),
        "/org/freedesktop/Notifications".to_string(),
        "--method".to_string(),
        "org.freedesktop.Notifications.Notify".to_string(),
        "--".to_string(),
        gvariant_string("jeesh"),
        "0".to_string(),
        gvariant_string(""),
        gvariant_string(&notification.summary),
        gvariant_string(&notification.body),
        "[]".to_string(),
        format!("{{'urgency': <byte {urgency_byte}>}}"),
        "-1".to_string(),
    ]
}

fn gvariant_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Build the argument vector passed to `osascript` on macOS when neither
/// `notify-send` nor `gdbus` is available.
#[must_use]
pub fn osascript_notify_args(notification: &Notification) -> Vec<String> {
    let script = format!(
        "display notification {} with title {}",
        applescript_string(&notification.body),
        applescript_string(&notification.summary),
    );
    vec!["-e".to_string(), script]
}

fn applescript_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' => out.push(' '),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Best-effort dispatch via `notify-send`, falling back to `gdbus` (Linux)
/// and `osascript` (macOS) when earlier tools are not on `PATH`.
///
/// Missing tools or notification daemon errors are ignored so agent hooks
/// never fail or block.
pub fn dispatch_notify_send(notification: &Notification) {
    let notify_res = Command::new("notify-send")
        .args(notify_send_args(notification))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    if !matches!(notify_res, Err(ref err) if err.kind() == std::io::ErrorKind::NotFound) {
        return;
    }

    let gdbus_res = Command::new("gdbus")
        .args(gdbus_notify_args(notification))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    if matches!(gdbus_res, Err(ref err) if err.kind() == std::io::ErrorKind::NotFound) {
        let _ = Command::new("osascript")
            .args(osascript_notify_args(notification))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state(
        agent: Option<AgentKind>,
        status: AgentStatus,
        message: Option<&str>,
    ) -> HookState {
        HookState {
            pane: "%10".to_string(),
            agent,
            status,
            updated_at: 123,
            message: message.map(ToOwned::to_owned),
            conversation_id: None,
            first_prompt: None,
        }
    }

    #[test]
    fn notify_enabled_respects_flag_and_env_default_off() {
        assert!(!notify_enabled(false, None));
        assert!(!notify_enabled(false, Some("")));
        assert!(!notify_enabled(false, Some("0")));
        assert!(!notify_enabled(false, Some("false")));
        assert!(notify_enabled(true, None));
        assert!(notify_enabled_with_default(false, None, true));
        assert!(!notify_enabled_with_default(false, Some("0"), true));
        assert!(!notify_enabled_with_default(false, Some("false"), true));
        assert!(notify_enabled_with_default(false, Some("1"), false));
        assert!(notify_enabled(true, Some("0")));
        assert!(notify_enabled(false, Some("1")));
        assert!(notify_enabled(false, Some("TRUE")));
        assert!(notify_enabled(false, Some("yes")));
        assert!(notify_enabled(false, Some("on")));
    }

    #[test]
    fn transition_only_fires_for_new_waiting_or_idle_states() {
        assert!(should_notify_transition(None, AgentStatus::Waiting));
        assert!(should_notify_transition(
            Some(AgentStatus::Working),
            AgentStatus::Waiting
        ));
        assert!(should_notify_transition(
            Some(AgentStatus::Working),
            AgentStatus::Idle
        ));
        assert!(should_notify_transition(
            Some(AgentStatus::Waiting),
            AgentStatus::Idle
        ));

        // Suppress duplicates and non-alerting statuses.
        assert!(!should_notify_transition(
            Some(AgentStatus::Waiting),
            AgentStatus::Waiting
        ));
        assert!(!should_notify_transition(
            Some(AgentStatus::Idle),
            AgentStatus::Idle
        ));
        assert!(!should_notify_transition(None, AgentStatus::Working));
        assert!(!should_notify_transition(
            Some(AgentStatus::Idle),
            AgentStatus::Working
        ));
        assert!(!should_notify_transition(None, AgentStatus::Unknown));
    }

    fn sample_activity(session: &str, window: u32, cwd: &str, title: &str) -> PaneActivity {
        PaneActivity {
            session_name: session.to_string(),
            window_index: window,
            is_active_attached: false,
            cwd: cwd.to_string(),
            pane_title: title.to_string(),
        }
    }

    #[test]
    fn active_attached_pane_suppresses_notification() {
        let mut focused = sample_activity("keyboard", 4, "/home/ender/coding/keyboard", "");
        focused.is_active_attached = true;
        let background = sample_activity("keyboard", 4, "/home/ender/coding/keyboard", "");

        assert!(is_suppressed_by_focus(Some(&focused)));
        assert!(!is_suppressed_by_focus(Some(&background)));
        assert!(!is_suppressed_by_focus(None));
    }

    #[test]
    fn builds_clean_notifications_and_dispatch_args() {
        let state = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("Claude needs your permission to use Bash"),
        );
        let activity = sample_activity("keyboard", 4, "/home/ender/coding/keyboard", "✳ cmo");

        let notif = build_notification(&state, Some(&activity), Some("cmo"));
        assert_eq!(notif.urgency, "normal");
        assert_eq!(notif.summary, "keyboard · Needs approval");
        assert_eq!(notif.body, "Approve Bash\ncmo · claude · keyboard:4");
        assert_eq!(
            notify_send_args(&notif),
            vec![
                "-a",
                "jeesh",
                "-u",
                "normal",
                "keyboard · Needs approval",
                "Approve Bash\ncmo · claude · keyboard:4",
            ]
        );

        // Idle with conversation title surfaces title + compact agent/window footer.
        let idle = sample_state(Some(AgentKind::Agy), AgentStatus::Idle, None);
        let jeesh_act = sample_activity("main", 2, "/home/ender/coding/jeesh", "agy");
        let idle_notif = build_notification(&idle, Some(&jeesh_act), Some("Fix sidebar sort"));
        assert_eq!(idle_notif.urgency, "low");
        assert_eq!(idle_notif.summary, "jeesh · Done");
        assert_eq!(idle_notif.body, "Fix sidebar sort\nagy · main:2");

        // Title equal to project name is deduplicated.
        let dup_title = build_notification(&idle, Some(&jeesh_act), Some("jeesh"));
        assert_eq!(dup_title.summary, "jeesh · Done");
        assert_eq!(dup_title.body, "agy · main:2");

        // Fallback outside tmux uses agent name in summary and pane ID in body.
        let no_tmux = build_notification(&idle, None, None);
        assert_eq!(no_tmux.summary, "agy · Done");
        assert_eq!(no_tmux.body, "%10");

        let gdbus_args = gdbus_notify_args(&notif);
        assert_eq!(gdbus_args[0], "call");
        assert_eq!(gdbus_args[7], "org.freedesktop.Notifications.Notify");
        assert_eq!(gdbus_args[9], "\"jeesh\"");
        assert_eq!(gdbus_args[12], "\"keyboard · Needs approval\"");
        assert_eq!(
            gdbus_args[13],
            "\"Approve Bash\\ncmo · claude · keyboard:4\""
        );
        assert_eq!(gdbus_args[15], "{'urgency': <byte 1>}");

        let escaped = gvariant_string("say \"hi\" \\ [now]\n");
        assert_eq!(escaped, "\"say \\\"hi\\\" \\\\ [now]\\n\"");

        let osa = osascript_notify_args(&notif);
        assert_eq!(osa[0], "-e");
        assert_eq!(
            osa[1],
            "display notification \"Approve Bash cmo · claude · keyboard:4\" with title \"keyboard · Needs approval\""
        );
    }

    #[test]
    fn normalizes_and_filters_noisy_hook_messages() {
        let act = sample_activity("jeesh", 4, "/home/ender/coding/jeesh", "");

        // Boilerplate Claude input prompt is dropped so the title shines.
        let waiting_input = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("Claude is waiting for your input"),
        );
        let n = build_notification(&waiting_input, Some(&act), Some("Refactor notify"));
        assert_eq!(n.summary, "jeesh · Needs input");
        assert_eq!(n.body, "Refactor notify\nclaude · jeesh:4");

        // Raw notification_type enums are cleaned up.
        let perm_enum = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("permission_prompt"),
        );
        let n = build_notification(&perm_enum, Some(&act), None);
        assert_eq!(n.summary, "jeesh · Needs approval");
        assert_eq!(n.body, "claude · jeesh:4");

        let idle_enum = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("idle_prompt"),
        );
        let n = build_notification(&idle_enum, Some(&act), None);
        assert_eq!(n.summary, "jeesh · Needs input");
        assert_eq!(n.body, "claude · jeesh:4");

        // Tool prefix turns into concise approval line.
        let tool_req = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("tool: Edit"),
        );
        let n = build_notification(&tool_req, Some(&act), None);
        assert_eq!(n.summary, "jeesh · Needs approval");
        assert_eq!(n.body, "Approve Edit\nclaude · jeesh:4");

        // Boilerplate Stop termination reasons and duplicate first_prompt echoes are dropped.
        let completed = sample_state(Some(AgentKind::Agy), AgentStatus::Idle, Some("completed"));
        let n = build_notification(&completed, Some(&act), Some("Clean up notifications"));
        assert_eq!(n.summary, "jeesh · Done");
        assert_eq!(n.body, "Clean up notifications\nagy · jeesh:4");

        let mut prompt_echo =
            sample_state(Some(AgentKind::Agy), AgentStatus::Idle, Some("Work on m-8"));
        prompt_echo.first_prompt = Some("Work on m-8".to_string());
        let n = build_notification(&prompt_echo, Some(&act), Some("Work on m-8"));
        assert_eq!(n.summary, "jeesh · Done");
        assert_eq!(n.body, "Work on m-8\nagy · jeesh:4");

        // Non-boilerplate idle message (e.g. error or MAX_STEPS) is preserved.
        let error_stop = sample_state(
            Some(AgentKind::Agy),
            AgentStatus::Idle,
            Some("MAX_STEPS reached"),
        );
        let n = build_notification(&error_stop, Some(&act), Some("Refactor auth"));
        assert_eq!(n.summary, "jeesh · Done");
        assert_eq!(n.body, "MAX_STEPS reached\nRefactor auth · agy · jeesh:4");
    }
}
