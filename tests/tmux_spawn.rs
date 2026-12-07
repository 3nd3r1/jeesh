mod common;

use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::tmux::TmuxClient;

fn wait_for_file(path: &Path) -> String {
    for _ in 0..80 {
        if let Ok(content) = fs::read_to_string(path)
            && !content.trim().is_empty()
        {
            return content.trim().to_string();
        }
        thread::sleep(Duration::from_millis(25));
    }
    panic!("timed out waiting for {}", path.display());
}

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
    let work_dir = tmux.tmpdir().join("project with spaces");
    fs::create_dir_all(&work_dir).unwrap();
    let canonical_work = fs::canonicalize(&work_dir).unwrap();
    let caller_cwd = fs::canonicalize(std::env::current_dir().unwrap()).unwrap();
    assert_ne!(canonical_work, caller_cwd);

    tmux.new_session_in("work", &canonical_work, "sleep 300");

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let pwd_file = tmux.tmpdir().join("spawned-pwd.txt");
    let spawned_pane = client
        .spawn_window(
            "work",
            &format!(
                "bash -c 'pwd > \"{}\"; exec -a agy bash -c \"read dummy\"'",
                pwd_file.display()
            ),
        )
        .unwrap();
    assert!(spawned_pane.starts_with('%'));

    let actual_pwd = fs::canonicalize(wait_for_file(&pwd_file)).unwrap();
    assert_eq!(actual_pwd, canonical_work);

    let mut found = false;
    for _ in 0..80 {
        let panes = client.list_panes().unwrap();
        if panes.iter().any(|p| {
            p.pane_id == spawned_pane
                && p.session_name == "work"
                && p.agent == Some(AgentKind::Agy)
                && fs::canonicalize(&p.cwd).ok().as_deref() == Some(canonical_work.as_path())
        }) {
            found = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        found,
        "expected spawned pane {spawned_pane} in session 'work' classified as agy in {}",
        canonical_work.display()
    );

    // Spawning in a nonexistent session returns a tmux error.
    assert!(
        client
            .spawn_agent_window("does-not-exist", AgentKind::Claude)
            .is_err()
    );
}

#[test]
fn spawn_falls_back_to_pane_cwd_and_degrades_gracefully_when_dirs_missing() {
    let tmux = TestTmux::start();
    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));

    // 1. Session's initial #{session_path} is deleted, but a live pane exists in fallback_dir.
    let stale_root = tmux.tmpdir().join("stale-root");
    let fallback_dir = tmux.tmpdir().join("fallback-project");
    fs::create_dir_all(&stale_root).unwrap();
    fs::create_dir_all(&fallback_dir).unwrap();
    let canonical_fallback = fs::canonicalize(&fallback_dir).unwrap();

    let stale_pane = tmux.new_session_in("stale", &stale_root, "sleep 300");
    tmux.new_window_in("stale", &canonical_fallback, "sleep 300");
    client.kill_pane(&stale_pane).unwrap();
    fs::remove_dir(&stale_root).unwrap();

    // Wait for tmux to observe the fallback pane's updated cwd before spawning.
    let mut fallback_ready = false;
    for _ in 0..80 {
        let panes = client.list_panes().unwrap();
        if panes.iter().any(|p| {
            p.session_name == "stale"
                && fs::canonicalize(&p.cwd).ok().as_deref() == Some(canonical_fallback.as_path())
        }) {
            fallback_ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        fallback_ready,
        "timed out waiting for fallback pane cwd to become {}",
        canonical_fallback.display()
    );

    let fallback_pwd_file = tmux.tmpdir().join("fallback-pwd.txt");
    client
        .spawn_window(
            "stale",
            &format!(
                "bash -c 'pwd > \"{}\"; sleep 300'",
                fallback_pwd_file.display()
            ),
        )
        .unwrap();
    let actual_fallback_pwd = fs::canonicalize(wait_for_file(&fallback_pwd_file)).unwrap();
    assert_eq!(actual_fallback_pwd, canonical_fallback);

    // 2. Neither #{session_path} nor any pane cwd exists on disk: spawn still succeeds.
    let gone_dir = tmux.tmpdir().join("gone-dir");
    fs::create_dir_all(&gone_dir).unwrap();
    tmux.new_session_in("gone", &gone_dir, "sleep 300");
    fs::remove_dir(&gone_dir).unwrap();

    let spawned_pane = client.spawn_window("gone", "sleep 300").unwrap();
    assert!(spawned_pane.starts_with('%'));
}
