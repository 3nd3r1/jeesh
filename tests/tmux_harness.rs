mod common;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use common::{TestTmux, tmux_command};

#[test]
fn creates_sessions_and_lists_panes_on_isolated_socket() {
    let tmux = TestTmux::start();
    assert!(tmux.socket().starts_with("jeesh-test-"));

    let work_pane = tmux.new_session("work", "sleep 300");
    let extra_pane = tmux.new_window("work", "sleep 300");

    let panes =
        tmux.list_panes("#{pane_id}|#{session_name}|#{window_index}|#{pane_current_command}");

    assert_eq!(panes.len(), 3, "expected 3 panes, got: {panes:?}");
    assert!(
        panes.iter().any(|line| line.contains("|main|")),
        "missing main session in {panes:?}"
    );
    assert!(
        panes
            .iter()
            .any(|line| line.starts_with(&format!("{work_pane}|work|"))),
        "missing work pane {work_pane} in {panes:?}"
    );
    assert!(
        panes
            .iter()
            .any(|line| line.starts_with(&format!("{extra_pane}|work|"))),
        "missing extra pane {extra_pane} in {panes:?}"
    );
}

#[test]
fn tears_down_server_on_panic_unwind() {
    let mut socket = String::new();
    let mut tmpdir = PathBuf::new();

    let result = catch_unwind(AssertUnwindSafe(|| {
        let tmux = TestTmux::start();
        socket = tmux.socket().to_string();
        tmpdir = tmux.tmpdir().to_path_buf();

        assert!(
            tmux.try_run(&["has-session", "-t", "main"])
                .status
                .success()
        );
        panic!("simulated test failure");
    }));

    assert!(result.is_err(), "expected panic to be caught");
    assert!(
        !tmpdir.exists(),
        "temporary TMUX_TMPDIR {} should be removed on drop",
        tmpdir.display()
    );

    let check = tmux_command(&socket, &tmpdir)
        .arg("list-sessions")
        .output()
        .expect("failed to spawn tmux binary");
    assert!(
        !check.status.success(),
        "isolated tmux server {socket} should be stopped after drop"
    );
}

#[test]
fn child_tmux_command_clears_ambient_tmux_env() {
    let tmux = TestTmux::start();
    let output = tmux.run(&["display-message", "-p", "#{socket_path}"]);
    let socket_path = output.trim();

    assert!(
        socket_path.contains(tmux.socket()),
        "expected socket path {socket_path:?} to contain {}",
        tmux.socket()
    );
    assert!(
        socket_path.starts_with(tmux.tmpdir().to_string_lossy().as_ref()),
        "expected socket path {socket_path:?} to live inside {}",
        tmux.tmpdir().display()
    );
}
