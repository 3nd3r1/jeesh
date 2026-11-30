mod common;

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::tmux::TmuxClient;

fn named_blocking_cmd(argv0: &str) -> String {
    // tmux reads the foreground process's argv[0] (`/proc/<pid>/cmdline`) for
    // `pane_current_command`, so `exec -a <name>` cleanly simulates `claude`/`agy`.
    format!("bash -c 'exec -a {argv0} bash -c \"read dummy\"'")
}

#[test]
fn discovers_panes_across_multiple_sessions_and_classifies_agents() {
    let tmux = TestTmux::start();

    let claude_pane = tmux.new_session("alpha", &named_blocking_cmd("claude"));
    let agy_pane = tmux.new_window("alpha", &named_blocking_cmd("agy"));
    let shell_pane = tmux.new_session("beta", "sleep 300");

    // Set a title containing `|` and spaces to verify safe delimiter handling.
    tmux.run(&["select-pane", "-t", &claude_pane, "-T", "work | with pipes"]);

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));

    let mut panes = Vec::new();
    for _ in 0..40 {
        panes = client.list_panes().unwrap();
        let claude_ready = panes
            .iter()
            .any(|p| p.pane_id == claude_pane && p.agent == Some(AgentKind::Claude));
        let agy_ready = panes
            .iter()
            .any(|p| p.pane_id == agy_pane && p.agent == Some(AgentKind::Agy));
        if claude_ready && agy_ready {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }

    assert_eq!(panes.len(), 4, "expected 4 total panes, got: {panes:#?}");

    let found_claude = panes.iter().find(|p| p.pane_id == claude_pane).unwrap();
    assert_eq!(found_claude.session_name, "alpha");
    assert_eq!(found_claude.agent, Some(AgentKind::Claude));
    assert_eq!(found_claude.title, "work | with pipes");

    let found_agy = panes.iter().find(|p| p.pane_id == agy_pane).unwrap();
    assert_eq!(found_agy.session_name, "alpha");
    assert_eq!(found_agy.agent, Some(AgentKind::Agy));

    let found_shell = panes.iter().find(|p| p.pane_id == shell_pane).unwrap();
    assert_eq!(found_shell.session_name, "beta");
    assert_eq!(found_shell.agent, None);

    let agent_panes = client.list_agent_panes().unwrap();
    assert_eq!(agent_panes.len(), 2);
}

#[test]
fn list_panes_returns_empty_when_no_tmux_server_running() {
    let client = TmuxClient::for_socket(
        "jeesh-test-nonexistent-socket",
        Some(std::env::temp_dir().join("jeesh-no-server-dir")),
    );
    let panes = client.list_panes().unwrap();
    assert!(panes.is_empty());
}
