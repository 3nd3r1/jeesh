//! Hook event normalization for Claude Code and Antigravity CLI (`agy`).

use serde::Deserialize;

use crate::agent::AgentKind;
use crate::state::{AgentStatus, HookState, now_unix_secs, validate_pane_id};
use crate::{Error, Result};

/// Passive JSON payload written to stdout by `jeesh hook` so both Claude Code
/// and `agy` hooks receive a valid JSON object without altering agent decisions.
pub const PASSIVE_HOOK_RESPONSE: &str = "{}";

const MAX_MESSAGE_LEN: usize = 160;

/// Partial stdin JSON payload accepting both Claude Code (snake_case) and `agy` (camelCase) keys.
#[derive(Debug, Default, Deserialize)]
struct HookPayload {
    // Claude Code (snake_case)
    hook_event_name: Option<String>,
    session_id: Option<String>,
    transcript_path: Option<String>,
    tool_name: Option<String>,
    notification_type: Option<String>,
    message: Option<String>,
    prompt: Option<String>,

    // Antigravity CLI (`agy`, camelCase)
    #[serde(rename = "hookEventName")]
    agy_hook_event_name: Option<String>,
    #[serde(rename = "conversationId")]
    agy_conversation_id: Option<String>,
    #[serde(rename = "transcriptPath")]
    agy_transcript_path: Option<String>,
    #[serde(rename = "artifactDirectoryPath")]
    agy_artifact_dir: Option<String>,
    #[serde(rename = "lastUserInput")]
    agy_last_user_input: Option<String>,
    #[serde(rename = "terminationReason")]
    agy_termination_reason: Option<String>,
    #[serde(rename = "fullyIdle")]
    agy_fully_idle: Option<bool>,
    #[serde(rename = "toolCall")]
    agy_tool_call: Option<AgyToolCall>,
    error: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct AgyToolCall {
    name: Option<String>,
}

/// Normalize a hook invocation into a persisted [`HookState`].
pub fn build_hook_state(
    event: &str,
    pane: &str,
    explicit_agent: Option<&str>,
    stdin_json: Option<&str>,
) -> Result<HookState> {
    validate_pane_id(pane)?;

    let explicit_agent = match explicit_agent {
        Some(raw) => Some(
            AgentKind::from_name(raw)
                .ok_or_else(|| Error::Parse(format!("unsupported agent name: {raw:?}")))?,
        ),
        None => None,
    };

    let payload = parse_optional_payload(stdin_json);
    let effective_event = resolve_event_name(event, payload.as_ref());
    let status = resolve_status(effective_event, payload.as_ref())?;
    let agent = explicit_agent.or_else(|| payload.as_ref().and_then(infer_agent));
    let message = payload.as_ref().and_then(extract_message);
    let conversation_id = payload.as_ref().and_then(extract_conversation_id);
    let first_prompt = payload.as_ref().and_then(extract_prompt);

    Ok(HookState {
        pane: pane.to_string(),
        agent,
        status,
        updated_at: now_unix_secs(),
        message,
        conversation_id,
        first_prompt,
    })
}

/// Merge newly parsed hook state with the pane's previous persisted state.
///
/// Preserves `conversation_id` when omitted by follow-up events, keeps `first_prompt`
/// stable for the lifetime of a conversation (ignoring tool and follow-up prompts),
/// and resets `first_prompt` if a new `conversation_id` starts in the same pane.
#[must_use]
pub fn merge_with_previous(mut next: HookState, prev: Option<&HookState>) -> HookState {
    let Some(prev) = prev else {
        return next;
    };

    let conversation_changed = match (
        prev.conversation_id.as_deref(),
        next.conversation_id.as_deref(),
    ) {
        (Some(prev_id), Some(next_id)) => prev_id != next_id,
        _ => false,
    };

    if next.conversation_id.is_none() {
        next.conversation_id = prev.conversation_id.clone();
    }

    if !conversation_changed && prev.first_prompt.is_some() {
        next.first_prompt = prev.first_prompt.clone();
    }

    next
}

/// Map a Claude Code or `agy` lifecycle hook event name into [`AgentStatus`].
pub fn map_event_to_status(event: &str) -> Result<AgentStatus> {
    match event.trim().to_ascii_lowercase().as_str() {
        // Active work events (Claude Code + agy)
        "userpromptsubmit" | "preinvocation" | "postinvocation" | "pretooluse" | "posttooluse"
        | "subagentstop" => Ok(AgentStatus::Working),
        // Attention-needed events (Claude Code)
        "notification" | "permissionrequest" => Ok(AgentStatus::Waiting),
        // Idle / turn-complete events (Claude Code + agy)
        "stop" | "sessionstart" => Ok(AgentStatus::Idle),
        other => Err(Error::Parse(format!("unsupported hook event: {other:?}"))),
    }
}

fn resolve_status(event: &str, payload: Option<&HookPayload>) -> Result<AgentStatus> {
    let status = map_event_to_status(event)?;
    if status == AgentStatus::Idle
        && event.trim().eq_ignore_ascii_case("stop")
        && payload.and_then(|p| p.agy_fully_idle) == Some(false)
    {
        return Ok(AgentStatus::Working);
    }
    Ok(status)
}

fn parse_optional_payload(stdin_json: Option<&str>) -> Option<HookPayload> {
    let raw = stdin_json?.trim();
    if raw.is_empty() {
        return None;
    }
    serde_json::from_str::<HookPayload>(raw).ok()
}

fn resolve_event_name<'a>(cli_event: &'a str, payload: Option<&'a HookPayload>) -> &'a str {
    let trimmed = cli_event.trim();
    if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
        return trimmed;
    }
    payload
        .and_then(|p| {
            p.hook_event_name
                .as_deref()
                .or(p.agy_hook_event_name.as_deref())
        })
        .unwrap_or(trimmed)
}

fn infer_agent(payload: &HookPayload) -> Option<AgentKind> {
    let looks_like_agy = payload.agy_hook_event_name.is_some()
        || payload.agy_conversation_id.is_some()
        || payload.agy_artifact_dir.is_some()
        || payload.agy_fully_idle.is_some()
        || payload.agy_tool_call.is_some()
        || payload
            .agy_transcript_path
            .as_deref()
            .is_some_and(|p| p.contains("antigravity"));
    if looks_like_agy {
        return Some(AgentKind::Agy);
    }

    let looks_like_claude = payload.hook_event_name.is_some()
        || payload.session_id.is_some()
        || payload.notification_type.is_some()
        || payload
            .transcript_path
            .as_deref()
            .is_some_and(|p| p.contains(".claude"));
    if looks_like_claude {
        return Some(AgentKind::Claude);
    }

    None
}

fn extract_conversation_id(payload: &HookPayload) -> Option<String> {
    non_empty(payload.agy_conversation_id.as_deref())
        .or_else(|| non_empty(payload.session_id.as_deref()))
        .map(ToOwned::to_owned)
}

fn extract_prompt(payload: &HookPayload) -> Option<String> {
    non_empty(payload.prompt.as_deref())
        .or_else(|| non_empty(payload.agy_last_user_input.as_deref()))
        .map(truncate_single_line)
}

fn extract_message(payload: &HookPayload) -> Option<String> {
    if let Some(msg) = non_empty(payload.message.as_deref()) {
        return Some(truncate_single_line(msg));
    }
    if let Some(err) = non_empty(payload.error.as_deref()) {
        return Some(truncate_single_line(err));
    }
    if let Some(tool) = non_empty(payload.tool_name.as_deref())
        .or_else(|| non_empty(payload.agy_tool_call.as_ref()?.name.as_deref()))
    {
        return Some(truncate_single_line(&format!("tool: {tool}")));
    }
    if let Some(prompt) = non_empty(payload.prompt.as_deref())
        .or_else(|| non_empty(payload.agy_last_user_input.as_deref()))
    {
        return Some(truncate_single_line(prompt));
    }
    if let Some(kind) = non_empty(payload.notification_type.as_deref()) {
        return Some(truncate_single_line(kind));
    }
    if let Some(reason) = non_empty(payload.agy_termination_reason.as_deref())
        && !reason.eq_ignore_ascii_case("NO_TOOL_CALL")
    {
        return Some(truncate_single_line(reason));
    }
    None
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

fn truncate_single_line(input: &str) -> String {
    let first_line = input.lines().next().unwrap_or("").trim();
    let mut out = String::new();
    for (idx, ch) in first_line.chars().enumerate() {
        if idx >= MAX_MESSAGE_LEN {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_claude_and_agy_lifecycle_events() {
        for working in [
            "UserPromptSubmit",
            "PreInvocation",
            "PostInvocation",
            "PreToolUse",
            "PostToolUse",
            "SubagentStop",
        ] {
            assert_eq!(map_event_to_status(working).unwrap(), AgentStatus::Working);
        }

        for waiting in ["Notification", "PermissionRequest"] {
            assert_eq!(map_event_to_status(waiting).unwrap(), AgentStatus::Waiting);
        }

        for idle in ["Stop", "SessionStart"] {
            assert_eq!(map_event_to_status(idle).unwrap(), AgentStatus::Idle);
        }

        assert!(map_event_to_status("TotallyUnknown").is_err());
    }

    #[test]
    fn normalizes_claude_notification_payload() {
        let stdin = r#"{
            "session_id": "abc-123",
            "hook_event_name": "Notification",
            "notification_type": "permission_prompt",
            "message": "Claude needs your permission to use Bash"
        }"#;

        let state = build_hook_state("Notification", "%12", None, Some(stdin)).unwrap();
        assert_eq!(state.pane, "%12");
        assert_eq!(state.agent, Some(AgentKind::Claude));
        assert_eq!(state.status, AgentStatus::Waiting);
        assert_eq!(
            state.message.as_deref(),
            Some("Claude needs your permission to use Bash")
        );
    }

    #[test]
    fn normalizes_agy_pre_invocation_and_tool_payloads() {
        let pre_inv = r#"{
            "conversationId": "ec33ebf9-0cba-4100-8142-c61503f6c587",
            "transcriptPath": "/tmp/.gemini/antigravity-cli/transcript.jsonl",
            "hookEventName": "PreInvocation",
            "lastUserInput": "Fix the failing unit test\nsecond line ignored"
        }"#;
        let state = build_hook_state("PreInvocation", "%7", None, Some(pre_inv)).unwrap();
        assert_eq!(state.pane, "%7");
        assert_eq!(state.agent, Some(AgentKind::Agy));
        assert_eq!(state.status, AgentStatus::Working);
        assert_eq!(state.message.as_deref(), Some("Fix the failing unit test"));

        let post_tool = r#"{
            "hookEventName": "PostToolUse",
            "toolCall": { "id": "t1", "name": "run_command" }
        }"#;
        let tool_state = build_hook_state("PostToolUse", "%7", None, Some(post_tool)).unwrap();
        assert_eq!(tool_state.agent, Some(AgentKind::Agy));
        assert_eq!(tool_state.status, AgentStatus::Working);
        assert_eq!(tool_state.message.as_deref(), Some("tool: run_command"));
    }

    #[test]
    fn auto_event_reads_hook_event_name_from_stdin() {
        let stdin = r#"{"hookEventName": "Stop", "terminationReason": "NO_TOOL_CALL"}"#;
        let state = build_hook_state("auto", "%3", None, Some(stdin)).unwrap();
        assert_eq!(state.agent, Some(AgentKind::Agy));
        assert_eq!(state.status, AgentStatus::Idle);
        assert_eq!(state.message, None);
    }

    #[test]
    fn explicit_agent_overrides_inference_and_rejects_invalid_agent() {
        let state = build_hook_state("Stop", "%5", Some("claude"), None).unwrap();
        assert_eq!(state.agent, Some(AgentKind::Claude));
        assert_eq!(state.status, AgentStatus::Idle);

        assert!(build_hook_state("Stop", "%5", Some("unknown-bot"), None).is_err());
    }

    #[test]
    fn agy_stop_with_active_background_tasks_stays_working() {
        let active_bg = r#"{
            "conversationId": "45f04517-1fb4-4ea8-b4f0-27dbe3829c08",
            "hookEventName": "Stop",
            "terminationReason": "NO_TOOL_CALL",
            "fullyIdle": false,
            "lastUserInput": "Work on m-6"
        }"#;
        let state = build_hook_state("Stop", "%21", Some("agy"), Some(active_bg)).unwrap();
        assert_eq!(state.agent, Some(AgentKind::Agy));
        assert_eq!(state.status, AgentStatus::Working);
        assert_eq!(state.message.as_deref(), Some("Work on m-6"));
        assert!(!crate::notify::should_notify_transition(
            Some(AgentStatus::Working),
            state.status
        ));

        let fully_idle = r#"{
            "conversationId": "45f04517-1fb4-4ea8-b4f0-27dbe3829c08",
            "hookEventName": "Stop",
            "terminationReason": "NO_TOOL_CALL",
            "fullyIdle": true,
            "lastUserInput": "Work on m-6"
        }"#;
        let idle_state = build_hook_state("Stop", "%21", Some("agy"), Some(fully_idle)).unwrap();
        assert_eq!(idle_state.agent, Some(AgentKind::Agy));
        assert_eq!(idle_state.status, AgentStatus::Idle);
        assert!(crate::notify::should_notify_transition(
            Some(AgentStatus::Working),
            idle_state.status
        ));

        // Omitted fullyIdle (minimal agy payload) and Claude Code Stop both remain Idle.
        let omitted = r#"{"hookEventName": "Stop", "terminationReason": "NO_TOOL_CALL"}"#;
        let omitted_state = build_hook_state("Stop", "%21", Some("agy"), Some(omitted)).unwrap();
        assert_eq!(omitted_state.status, AgentStatus::Idle);

        let claude_stop = r#"{"session_id": "abc-123", "hook_event_name": "Stop"}"#;
        let claude_state = build_hook_state("Stop", "%39", None, Some(claude_stop)).unwrap();
        assert_eq!(claude_state.agent, Some(AgentKind::Claude));
        assert_eq!(claude_state.status, AgentStatus::Idle);
    }

    #[test]
    fn persists_conversation_id_and_keeps_first_prompt_stable_within_conversation() {
        let first = build_hook_state(
            "PreInvocation",
            "%7",
            Some("agy"),
            Some(
                r#"{
                    "conversationId": "conv-1",
                    "hookEventName": "PreInvocation",
                    "lastUserInput": "Refactor discovery titles\nwith more detail"
                }"#,
            ),
        )
        .unwrap();
        let first = merge_with_previous(first, None);
        assert_eq!(first.conversation_id.as_deref(), Some("conv-1"));
        assert_eq!(
            first.first_prompt.as_deref(),
            Some("Refactor discovery titles")
        );

        // Tool event without conversationId or prompt preserves both fields.
        let tool = build_hook_state(
            "PreToolUse",
            "%7",
            Some("agy"),
            Some(r#"{"hookEventName": "PreToolUse", "toolCall": {"name": "Bash"}}"#),
        )
        .unwrap();
        let tool = merge_with_previous(tool, Some(&first));
        assert_eq!(tool.conversation_id.as_deref(), Some("conv-1"));
        assert_eq!(
            tool.first_prompt.as_deref(),
            Some("Refactor discovery titles")
        );

        // Follow-up prompt in the same conversation does not overwrite first_prompt.
        let followup = build_hook_state(
            "PreInvocation",
            "%7",
            Some("agy"),
            Some(
                r#"{
                    "conversationId": "conv-1",
                    "hookEventName": "PreInvocation",
                    "lastUserInput": "Second follow-up question"
                }"#,
            ),
        )
        .unwrap();
        let followup = merge_with_previous(followup, Some(&tool));
        assert_eq!(
            followup.first_prompt.as_deref(),
            Some("Refactor discovery titles")
        );

        // A new conversationId in the same pane resets first_prompt.
        let new_conv = build_hook_state(
            "PreInvocation",
            "%7",
            Some("agy"),
            Some(
                r#"{
                    "conversationId": "conv-2",
                    "hookEventName": "PreInvocation",
                    "lastUserInput": "Fresh task prompt"
                }"#,
            ),
        )
        .unwrap();
        let new_conv = merge_with_previous(new_conv, Some(&followup));
        assert_eq!(new_conv.conversation_id.as_deref(), Some("conv-2"));
        assert_eq!(new_conv.first_prompt.as_deref(), Some("Fresh task prompt"));
    }
}
