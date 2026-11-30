mod common;

use std::thread;
use std::time::Duration;

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::tmux::TmuxClient;

#[test]
fn list_sessions_returns_sorted_sessions_and_empty_when_no_server() {
    let missing = TmuxClient::for_socket("jeesh-no-such-session-server", None);
    assert!(missing.list_sessions().unwrap().is_empty());

    let tmux = TestTmux::start();
    tmux.new_session("zeta", "sleep 300");
    tmux.new_session("alpha", "sleep 300");

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let sessions = client.list_sessions().unwrap();
    let names: Vec<&str> = sessions.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["alpha", "main", "zeta"]);
    assert!(sessions.iter().all(|s| !s.path.is_empty()));
}

#[test]
fn spawns_window_in_target_session_and_returns_live_pane_id() {
    let tmux = TestTmux::start();
    tmux.new_session("work", "sleep 300");

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let spawned_pane = client
        .spawn_window("work", "bash -c 'exec -a agy bash -c \"read dummy\"'")
        .unwrap();
    assert!(spawned_pane.starts_with('%'));

    let mut found = false;
    for _ in 0..80 {
        let panes = client.list_panes().unwrap();
        if panes.iter().any(|p| {
            p.pane_id == spawned_pane && p.session_name == "work" && p.agent == Some(AgentKind::Agy)
        }) {
            found = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        found,
        "expected spawned pane {spawned_pane} in session 'work' classified as agy"
    );

    // Spawning in a nonexistent session returns a tmux error.
    assert!(
        client
            .spawn_agent_window("does-not-exist", AgentKind::Claude)
            .is_err()
    );
}
