//! Optional desktop notifications via `notify-send` for background agent hook transitions.

use std::process::{Command, Stdio};

use crate::agent::AgentKind;
use crate::state::{AgentStatus, HookState};
use crate::tmux::PaneActivity;

/// Environment variable that opts into desktop notifications on `jeesh hook`.
pub const NOTIFY_ENV: &str = "JEESH_NOTIFY";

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

/// Build the title, body, and urgency for a `waiting` or `idle` hook notification.
#[must_use]
pub fn build_notification(state: &HookState, activity: Option<&PaneActivity>) -> Notification {
    let agent = state.agent.map_or("agent", AgentKind::as_str);
    let status = state.status.as_str();
    let urgency = match state.status {
        AgentStatus::Waiting => "normal",
        AgentStatus::Idle | AgentStatus::Working | AgentStatus::Unknown => "low",
    };

    let summary = format!("jeesh: {agent} {status}");
    let target = activity.map(PaneActivity::target);
    let message = state
        .message
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty());

    let body = match (target.as_deref(), message) {
        (Some(target), Some(msg)) => format!("{target} — {msg}"),
        (Some(target), None) => target.to_string(),
        (None, Some(msg)) => msg.to_string(),
        (None, None) => state.pane.clone(),
    };

    Notification {
        urgency,
        summary,
        body,
    }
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

    #[test]
    fn active_attached_pane_suppresses_notification() {
        let focused = PaneActivity {
            session_name: "keyboard".to_string(),
            window_index: 4,
            is_active_attached: true,
        };
        let background = PaneActivity {
            session_name: "keyboard".to_string(),
            window_index: 4,
            is_active_attached: false,
        };

        assert!(is_suppressed_by_focus(Some(&focused)));
        assert!(!is_suppressed_by_focus(Some(&background)));
        assert!(!is_suppressed_by_focus(None));
    }

    #[test]
    fn builds_notification_and_notify_send_args() {
        let state = sample_state(
            Some(AgentKind::Claude),
            AgentStatus::Waiting,
            Some("Approve bash?"),
        );
        let activity = PaneActivity {
            session_name: "keyboard".to_string(),
            window_index: 4,
            is_active_attached: false,
        };

        let notif = build_notification(&state, Some(&activity));
        assert_eq!(notif.urgency, "normal");
        assert_eq!(notif.summary, "jeesh: claude waiting");
        assert_eq!(notif.body, "keyboard:4 — Approve bash?");
        assert_eq!(
            notify_send_args(&notif),
            vec![
                "-a",
                "jeesh",
                "-u",
                "normal",
                "jeesh: claude waiting",
                "keyboard:4 — Approve bash?",
            ]
        );

        let idle_no_msg = sample_state(Some(AgentKind::Agy), AgentStatus::Idle, None);
        let idle_notif = build_notification(&idle_no_msg, Some(&activity));
        assert_eq!(idle_notif.urgency, "low");
        assert_eq!(idle_notif.summary, "jeesh: agy idle");
        assert_eq!(idle_notif.body, "keyboard:4");

        let no_tmux = build_notification(&idle_no_msg, None);
        assert_eq!(no_tmux.body, "%10");

        let gdbus_args = gdbus_notify_args(&notif);
        assert_eq!(gdbus_args[0], "call");
        assert_eq!(gdbus_args[7], "org.freedesktop.Notifications.Notify");
        assert_eq!(gdbus_args[9], "\"jeesh\"");
        assert_eq!(gdbus_args[12], "\"jeesh: claude waiting\"");
        assert_eq!(gdbus_args[13], "\"keyboard:4 — Approve bash?\"");
        assert_eq!(gdbus_args[15], "{'urgency': <byte 1>}");

        let escaped = gvariant_string("say \"hi\" \\ [now]\n");
        assert_eq!(escaped, "\"say \\\"hi\\\" \\\\ [now]\\n\"");

        let osa = osascript_notify_args(&notif);
        assert_eq!(osa[0], "-e");
        assert_eq!(
            osa[1],
            "display notification \"keyboard:4 — Approve bash?\" with title \"jeesh: claude waiting\""
        );
    }
}
