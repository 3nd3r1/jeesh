use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use jeesh::agent::AgentKind;
use jeesh::state::{AgentStatus, HookState};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn jeesh() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

fn temp_runtime_dir(label: &str) -> std::path::PathBuf {
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "jeesh-cli-smoke-{label}-{}-{id}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn help_and_version_succeed() {
    let help = jeesh().arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("hook"));
    assert!(stdout.contains("list"));
    assert!(stdout.contains("capture"));
    assert!(stdout.contains("send"));

    let version = jeesh().arg("--version").output().unwrap();
    assert!(version.status.success());
    let version_out = String::from_utf8_lossy(&version.stdout);
    assert_eq!(version_out.trim(), format!("jeesh {}", jeesh::VERSION));
}

#[test]
fn stubs_parse_and_report_unimplemented() {
    let cases: &[(&[&str], &str)] = &[
        (&[], "interactive TUI"),
        (&["list", "--json"], "`list` command"),
        (&["capture", "%1"], "`capture` command"),
        (&["send", "%1", "hello"], "`send` command"),
    ];

    for (args, expected) in cases {
        let output = jeesh().args(*args).output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(1),
            "args {args:?} should exit with code 1"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected) && stderr.contains("not implemented yet"),
            "unexpected stderr for {args:?}: {stderr}"
        );
    }
}

#[test]
fn hook_writes_claude_and_agy_state_and_emits_passive_json() {
    let runtime_dir = temp_runtime_dir("hook");

    // Claude Code hook via $TMUX_PANE + snake_case JSON on stdin.
    let mut child = jeesh()
        .args(["hook", "Notification"])
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env("TMUX_PANE", "%10")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(br#"{"hook_event_name":"Notification","message":"Approve tool call?"}"#)
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");

    let raw = fs::read_to_string(runtime_dir.join("jeesh/%10.json")).unwrap();
    let state: HookState = serde_json::from_str(&raw).unwrap();
    assert_eq!(state.pane, "%10");
    assert_eq!(state.agent, Some(AgentKind::Claude));
    assert_eq!(state.status, AgentStatus::Waiting);
    assert_eq!(state.message.as_deref(), Some("Approve tool call?"));

    // agy hook via --pane + camelCase JSON on stdin.
    let mut child = jeesh()
        .args(["hook", "PreInvocation", "--pane", "%7"])
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env_remove("TMUX_PANE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(br#"{"hookEventName":"PreInvocation","lastUserInput":"Run tests"}"#)
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");

    let raw = fs::read_to_string(runtime_dir.join("jeesh/%7.json")).unwrap();
    let state: HookState = serde_json::from_str(&raw).unwrap();
    assert_eq!(state.pane, "%7");
    assert_eq!(state.agent, Some(AgentKind::Agy));
    assert_eq!(state.status, AgentStatus::Working);
    assert_eq!(state.message.as_deref(), Some("Run tests"));

    let _ = fs::remove_dir_all(&runtime_dir);
}

#[test]
fn hook_is_noop_outside_tmux_when_no_pane_given() {
    let runtime_dir = temp_runtime_dir("noop");

    let out = jeesh()
        .args(["hook", "Stop"])
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env_remove("TMUX_PANE")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");
    assert!(!runtime_dir.join("jeesh").exists());

    let _ = fs::remove_dir_all(&runtime_dir);
}

#[test]
fn invalid_usage_exits_with_code_2() {
    let output = jeesh().arg("not-a-command").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"));
}
