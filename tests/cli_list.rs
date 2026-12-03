mod common;

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::discovery::AgentInstance;
use jeesh::state::AgentStatus;

fn jeesh_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

fn named_blocking_cmd(argv0: &str) -> String {
    format!("bash -c 'exec -a {argv0} bash -c \"read dummy\"'")
}

#[test]
fn list_json_and_human_output_enrich_agents_and_prune_stale_state() {
    let tmux = TestTmux::start();
    let runtime_dir = tmux.tmpdir().join("runtime");
    let claude_dir = tmux.tmpdir().join("claude-sessions");
    fs::create_dir_all(&runtime_dir).unwrap();
    fs::create_dir_all(&claude_dir).unwrap();

    let claude_pane = tmux.new_session("keyboard", &named_blocking_cmd("claude"));
    let agy_pane = tmux.new_session("jeesh", &named_blocking_cmd("agy"));
    let _shell_pane = tmux.new_window("jeesh", "sleep 300");

    // Wait until tmux reports the exec'd argv[0] names for both panes.
    for _ in 0..40 {
        let panes = tmux.list_panes("#{pane_id}|#{pane_current_command}");
        let claude_ready = panes.iter().any(|p| p == &format!("{claude_pane}|claude"));
        let agy_ready = panes.iter().any(|p| p == &format!("{agy_pane}|agy"));
        if claude_ready && agy_ready {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }

    // Write Claude session metadata matching claude_pane via its `tmux` field.
    fs::write(
        claude_dir.join("54321.json"),
        format!(
            r#"{{
                "pid": 54321,
                "sessionId": "sess-keyboard-1",
                "cwd": "/home/ender/coding/keyboard",
                "startedAt": 1796028425321,
                "tmux": "keyboard:@1.{claude_pane}",
                "name": "keyboard-cmo",
                "agent": "cmo"
            }}"#
        ),
    )
    .unwrap();

    // Record hook state for claude_pane (waiting) via `jeesh hook`.
    let mut hook = jeesh_bin()
        .args(["hook", "Notification"])
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env("TMUX_PANE", &claude_pane)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    hook.stdin
        .as_mut()
        .unwrap()
        .write_all(br#"{"hook_event_name":"Notification","message":"Approve tool call?"}"#)
        .unwrap();
    assert!(hook.wait().unwrap().success());

    // Record hook state for agy_pane (working) via `jeesh hook`.
    let mut hook = jeesh_bin()
        .args(["hook", "PreInvocation", "--pane", &agy_pane])
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env_remove("TMUX_PANE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    hook.stdin
        .as_mut()
        .unwrap()
        .write_all(br#"{"hookEventName":"PreInvocation","lastUserInput":"Implement list"}"#)
        .unwrap();
    assert!(hook.wait().unwrap().success());

    // Plant a stale hook state file for a non-existent pane %999.
    let stale_file = runtime_dir.join("jeesh/%999.json");
    fs::write(
        &stale_file,
        r#"{"pane":"%999","agent":"agy","status":"idle","updated_at":1}"#,
    )
    .unwrap();
    assert!(stale_file.exists());

    // Run `jeesh list --json` against the isolated tmux socket.
    let json_out = jeesh_bin()
        .args(["list", "--json"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env("JEESH_CLAUDE_SESSIONS_DIR", &claude_dir)
        .output()
        .unwrap();
    assert!(
        json_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&json_out.stderr)
    );

    let agents: Vec<AgentInstance> = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(agents.len(), 2, "expected 2 agents, got: {agents:#?}");

    // Waiting agent must sort first with Claude metadata + hook message.
    assert_eq!(agents[0].pane_id, claude_pane);
    assert_eq!(agents[0].agent, AgentKind::Claude);
    assert_eq!(agents[0].status, AgentStatus::Waiting);
    assert_eq!(agents[0].tmux_session, "keyboard");
    assert_eq!(agents[0].session_id.as_deref(), Some("sess-keyboard-1"));
    assert_eq!(agents[0].session_name.as_deref(), Some("keyboard-cmo"));
    assert_eq!(agents[0].agent_role.as_deref(), Some("cmo"));
    assert_eq!(agents[0].message.as_deref(), Some("Approve tool call?"));
    assert!(!agents[0].project.is_empty());
    assert_eq!(agents[0].display_title, agents[0].project);

    // Working agy agent sorts second and falls back to first_prompt for display_title.
    assert_eq!(agents[1].pane_id, agy_pane);
    assert_eq!(agents[1].agent, AgentKind::Agy);
    assert_eq!(agents[1].status, AgentStatus::Working);
    assert_eq!(agents[1].tmux_session, "jeesh");
    assert_eq!(agents[1].message.as_deref(), Some("Implement list"));
    assert_eq!(agents[1].display_title, "Implement list");

    // Stale %999.json must be pruned while live pane state files remain.
    assert!(!stale_file.exists(), "stale %999.json should be pruned");
    assert!(
        runtime_dir
            .join(format!("jeesh/{claude_pane}.json"))
            .exists()
    );
    assert!(runtime_dir.join(format!("jeesh/{agy_pane}.json")).exists());

    // Run human-readable `jeesh list`.
    let text_out = jeesh_bin()
        .arg("list")
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env("JEESH_CLAUDE_SESSIONS_DIR", &claude_dir)
        .output()
        .unwrap();
    assert!(text_out.status.success());
    let text = String::from_utf8_lossy(&text_out.stdout);
    assert!(text.contains("STATUS"));
    assert!(text.contains("waiting"));
    assert!(text.contains(&agents[0].display_title));
    assert!(text.contains("working"));
    assert!(text.contains("Implement list"));
}

#[test]
fn list_handles_no_running_tmux_server_gracefully() {
    let tmp = std::env::temp_dir().join(format!("jeesh-no-srv-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let json_out = jeesh_bin()
        .args(["list", "--json"])
        .env("JEESH_TMUX_SOCKET", "jeesh-test-missing-server")
        .env("TMUX_TMPDIR", &tmp)
        .env("XDG_RUNTIME_DIR", &tmp)
        .env("JEESH_CLAUDE_SESSIONS_DIR", &tmp)
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let agents: Vec<AgentInstance> = serde_json::from_slice(&json_out.stdout).unwrap();
    assert!(agents.is_empty());

    let text_out = jeesh_bin()
        .arg("list")
        .env("JEESH_TMUX_SOCKET", "jeesh-test-missing-server")
        .env("TMUX_TMPDIR", &tmp)
        .env("XDG_RUNTIME_DIR", &tmp)
        .env("JEESH_CLAUDE_SESSIONS_DIR", &tmp)
        .output()
        .unwrap();
    assert!(text_out.status.success());
    assert!(
        String::from_utf8_lossy(&text_out.stdout).contains("No live agent panes found."),
        "unexpected output: {}",
        String::from_utf8_lossy(&text_out.stdout)
    );

    let _ = fs::remove_dir_all(&tmp);
}
