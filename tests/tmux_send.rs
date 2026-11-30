mod common;

use std::fs;
use std::time::Duration;

use common::TestTmux;
use jeesh::tmux::{ControlKey, TmuxClient};

#[test]
fn sends_multiline_quoted_prompt_with_bracketed_paste_and_cleans_buffer() {
    let tmux = TestTmux::start();
    let out_file = tmux.tmpdir().join("pasted.bin");
    let ready_file = tmux.tmpdir().join("ready");

    // Enable bracketed-paste mode (`\033[?2004h`), disable echo, signal readiness,
    // and write all received bytes from the pane PTY into `out_file`.
    let script = format!(
        "stty -echo; printf '\\033[?2004h'; : > '{ready}'; cat > '{out}'",
        ready = ready_file.display(),
        out = out_file.display()
    );
    let pane = tmux.new_session("sender", &format!("sh -c \"{script}\""));

    for _ in 0..40 {
        if ready_file.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(ready_file.exists(), "reader pane did not become ready");

    // Give tmux a moment to process `\033[?2004h` from the pane PTY.
    std::thread::sleep(Duration::from_millis(50));

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let prompt =
        "line one with \"double quotes\" and 'single quotes'\nline two with $VAR & | pipes";
    client.send_prompt(&pane, prompt).unwrap();

    let mut received = String::new();
    for _ in 0..40 {
        if let Ok(contents) = fs::read_to_string(&out_file)
            && contents.contains("line two with $VAR & | pipes")
        {
            received = contents;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    assert!(
        received.contains("\x1b[200~") && received.contains("\x1b[201~"),
        "expected bracketed paste markers in received bytes: {received:?}"
    );
    assert!(
        received.contains(prompt),
        "expected exact multiline quoted prompt in {received:?}"
    );

    // Confirm no `jeesh` paste buffer was left behind on the tmux server.
    let buffers = tmux.try_run(&["list-buffers"]);
    let buffers_stdout = String::from_utf8_lossy(&buffers.stdout);
    assert!(
        !buffers_stdout.contains("jeesh"),
        "leftover jeesh buffer found: {buffers_stdout:?}"
    );
}

#[test]
fn sends_control_key_interrupt_to_target_pane() {
    let tmux = TestTmux::start();
    let marker = tmux.tmpdir().join("interrupted");
    let ready = tmux.tmpdir().join("int-ready");
    let script_path = tmux.tmpdir().join("trap.sh");

    let script = format!(
        "trap 'echo GOT_INT > \"{marker}\"; exit 0' INT\n: > \"{ready}\"\nwhile :; do sleep 0.05; done\n",
        marker = marker.display(),
        ready = ready.display()
    );
    fs::write(&script_path, script).unwrap();
    let pane = tmux.new_session("ctrl", &format!("sh {}", script_path.display()));

    for _ in 0..40 {
        if ready.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(ready.exists(), "trap pane did not become ready");

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    client
        .send_control_key(&pane, ControlKey::Interrupt)
        .unwrap();

    let mut content = String::new();
    for _ in 0..40 {
        if let Ok(text) = fs::read_to_string(&marker)
            && text.contains("GOT_INT")
        {
            content = text;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(content.trim(), "GOT_INT");
}

#[test]
fn validates_inputs_and_cleans_buffer_on_missing_pane() {
    let tmux = TestTmux::start();
    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));

    assert!(client.send_prompt("bad", "hello").is_err());
    assert!(client.send_prompt("%0", "").is_err());
    assert!(client.send_key("%0", "").is_err());
    assert!(client.jump_to_pane("bad").is_err());

    // Failed paste to a nonexistent pane must still clean up the `jeesh` buffer.
    assert!(client.send_prompt("%999", "hello").is_err());
    let buffers = tmux.try_run(&["list-buffers"]);
    let buffers_stdout = String::from_utf8_lossy(&buffers.stdout);
    assert!(
        !buffers_stdout.contains("jeesh"),
        "failed send_prompt leaked jeesh buffer: {buffers_stdout:?}"
    );
}
