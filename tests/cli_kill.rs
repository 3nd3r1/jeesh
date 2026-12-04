mod common;

use std::process::{Command, Stdio};

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::state::{AgentStatus, HookState, StateStore};
use jeesh::tmux::TmuxClient;

fn jeesh_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

#[test]
fn kill_closes_target_pane_and_removes_hook_state_via_cli() {
    let tmux = TestTmux::start();
    let pane = tmux.new_session("killme", "sleep 300");

    let runtime_dir = tmux.tmpdir().join("xdg-runtime");
    let store = StateStore::new(runtime_dir.join("jeesh"));
    let state_path = store
        .write(&HookState {
            pane: pane.clone(),
            agent: Some(AgentKind::Claude),
            status: AgentStatus::Idle,
            updated_at: 1_700_000_000,
            message: None,
            conversation_id: None,
            first_prompt: None,
        })
        .unwrap();
    assert!(state_path.exists());

    let out = jeesh_bin()
        .args(["kill", &pane])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let panes = client.list_panes().unwrap();
    assert!(
        !panes.iter().any(|p| p.pane_id == pane),
        "expected pane {pane} to be closed, remaining: {panes:?}"
    );
    assert!(
        !state_path.exists(),
        "expected hook state {} to be removed after kill",
        state_path.display()
    );
}

#[test]
fn kill_errors_cleanly_on_invalid_or_missing_pane() {
    let tmux = TestTmux::start();
    let runtime_dir = tmux.tmpdir().join("xdg-runtime");

    let bad_pane = jeesh_bin()
        .args(["kill", "bad"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(bad_pane.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad_pane.stderr).contains("invalid tmux pane id"));

    let missing_pane = jeesh_bin()
        .args(["kill", "%999"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(missing_pane.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing_pane.stderr).contains("tmux error:"));
}
