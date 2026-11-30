mod common;

use std::process::Command;

use common::TestTmux;
use jeesh::tmux::TmuxClient;

fn jeesh_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

#[test]
fn captures_ansi_output_via_library_and_cli() {
    let tmux = TestTmux::start();
    let pane = tmux.new_session(
        "preview",
        "sh -c 'printf \"\\033[32mgreen-banner\\033[0m\\nplain-line\\n\"; read dummy'",
    );

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));

    let mut captured = String::new();
    for _ in 0..40 {
        captured = client.capture_pane(&pane).unwrap();
        if captured.contains("green-banner") && captured.contains("plain-line") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }

    assert!(
        captured.contains("\x1b[32mgreen-banner"),
        "expected ANSI color sequence in library capture: {captured:?}"
    );
    assert!(captured.contains("plain-line"));

    let cli_out = jeesh_bin()
        .args(["capture", &pane])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .output()
        .unwrap();
    assert!(
        cli_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&cli_out.stderr)
    );
    let stdout = String::from_utf8_lossy(&cli_out.stdout);
    assert!(
        stdout.contains("\x1b[32mgreen-banner"),
        "expected ANSI color sequence in CLI capture: {stdout:?}"
    );
    assert!(stdout.contains("plain-line"));
}

#[test]
fn capture_errors_cleanly_for_missing_or_invalid_pane() {
    let tmux = TestTmux::start();
    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));

    assert!(client.capture_pane("%999").is_err());
    assert!(client.capture_pane("bad-pane").is_err());

    let missing = jeesh_bin()
        .args(["capture", "%999"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("tmux error:"),
        "stderr: {}",
        String::from_utf8_lossy(&missing.stderr)
    );

    let invalid = jeesh_bin()
        .args(["capture", "not-a-pane"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("invalid tmux pane id"),
        "stderr: {}",
        String::from_utf8_lossy(&invalid.stderr)
    );
}
