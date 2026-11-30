mod common;

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

use common::TestTmux;

fn jeesh_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

#[test]
fn send_inline_and_piped_multiline_prompts_via_cli() {
    let tmux = TestTmux::start();
    let out_file = tmux.tmpdir().join("cli-sent.txt");
    let ready_file = tmux.tmpdir().join("cli-ready");

    let script = format!(
        "stty -echo; : > '{ready}'; cat > '{out}'",
        ready = ready_file.display(),
        out = out_file.display()
    );
    let pane = tmux.new_session("cli-send", &format!("sh -c \"{script}\""));

    for _ in 0..40 {
        if ready_file.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(ready_file.exists());

    // 1. Inline message arguments.
    let inline = jeesh_bin()
        .args(["send", &pane, "hello", "from", "jeesh"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        inline.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&inline.stderr)
    );

    // 2. Multiline piped stdin (with single trailing newline stripped).
    let mut piped = jeesh_bin()
        .args(["send", &pane])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    piped
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"line one\nline two\n")
        .unwrap();
    let piped_out = piped.wait_with_output().unwrap();
    assert!(
        piped_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&piped_out.stderr)
    );

    let mut content = String::new();
    for _ in 0..40 {
        if let Ok(text) = fs::read_to_string(&out_file)
            && text.contains("line two")
        {
            content = text;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    assert_eq!(content, "hello from jeesh\nline one\nline two\n");
}

#[test]
fn send_key_alias_delivers_interrupt_via_cli() {
    let tmux = TestTmux::start();
    let marker = tmux.tmpdir().join("cli-int");
    let ready = tmux.tmpdir().join("cli-int-ready");
    let script_path = tmux.tmpdir().join("cli-trap.sh");

    fs::write(
        &script_path,
        format!(
            "trap 'echo CLI_INT > \"{marker}\"; exit 0' INT\n: > \"{ready}\"\nwhile :; do sleep 0.05; done\n",
            marker = marker.display(),
            ready = ready.display()
        ),
    )
    .unwrap();
    let pane = tmux.new_session("cli-ctrl", &format!("sh {}", script_path.display()));

    for _ in 0..40 {
        if ready.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(ready.exists());

    let out = jeesh_bin()
        .args(["send", &pane, "--key", "interrupt"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut content = String::new();
    for _ in 0..40 {
        if let Ok(text) = fs::read_to_string(&marker)
            && text.contains("CLI_INT")
        {
            content = text;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(content.trim(), "CLI_INT");
}

#[test]
fn send_errors_cleanly_on_empty_stdin_and_invalid_or_missing_pane() {
    let tmux = TestTmux::start();

    let empty_stdin = jeesh_bin()
        .args(["send", "%0"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(empty_stdin.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&empty_stdin.stderr).contains("empty"),
        "stderr: {}",
        String::from_utf8_lossy(&empty_stdin.stderr)
    );

    let bad_pane = jeesh_bin()
        .args(["send", "bad", "hi"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(bad_pane.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad_pane.stderr).contains("invalid tmux pane id"));

    let missing_pane = jeesh_bin()
        .args(["send", "%999", "--key", "Enter"])
        .env("JEESH_TMUX_SOCKET", tmux.socket())
        .env("TMUX_TMPDIR", tmux.tmpdir())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(missing_pane.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing_pane.stderr).contains("tmux error:"));
}
