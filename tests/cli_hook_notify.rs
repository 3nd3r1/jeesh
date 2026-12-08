mod common;

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use common::TestTmux;
use jeesh::tmux::TMUX_SOCKET_ENV;

fn jeesh() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

fn write_fake_bin(bin_dir: &Path, name: &str, log_file: &Path) {
    fs::create_dir_all(bin_dir).unwrap();
    let script = bin_dir.join(name);
    fs::write(
        &script,
        format!(
            "#!/bin/sh\nprintf '===INVOCATION===\\n' >> '{0}'\nfor arg in \"$@\"; do\n  printf 'ARG:%s\\n' \"$arg\" >> '{0}'\ndone\n",
            log_file.display()
        ),
    )
    .unwrap();
    let mut perms = fs::metadata(&script).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&script, perms).unwrap();
}

fn write_fake_notify_send(bin_dir: &Path, log_file: &Path) {
    write_fake_bin(bin_dir, "notify-send", log_file);
}

fn run_hook_with_stdin(
    args: &[&str],
    stdin_payload: &str,
    runtime_dir: &Path,
    path_env: &str,
    tmux: Option<&TestTmux>,
    jeesh_notify: Option<&str>,
) -> std::process::Output {
    let mut cmd = jeesh();
    cmd.args(args)
        .env("XDG_RUNTIME_DIR", runtime_dir)
        .env("PATH", path_env)
        .env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(tmux) = tmux {
        cmd.env(TMUX_SOCKET_ENV, tmux.socket())
            .env("TMUX_TMPDIR", tmux.tmpdir());
    } else {
        cmd.env_remove(TMUX_SOCKET_ENV);
    }

    match jeesh_notify {
        Some(val) => {
            cmd.env("JEESH_NOTIFY", val);
        }
        None => {
            cmd.env_remove("JEESH_NOTIFY");
        }
    }

    let mut child = cmd.spawn().unwrap();
    if !stdin_payload.is_empty() {
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(stdin_payload.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn hook_notify_invokes_notify_send_on_transitions_and_deduplicates() {
    let tmux = TestTmux::start();
    let project_dir = tmux.tmpdir().join("keyboard");
    fs::create_dir_all(&project_dir).unwrap();
    let pane = tmux.new_session_in("alerts", &project_dir, "sleep 300");
    let runtime_dir = tmux.tmpdir().join("runtime");
    let bin_dir = tmux.tmpdir().join("bin");
    let log_file = tmux.tmpdir().join("notify.log");
    write_fake_notify_send(&bin_dir, &log_file);

    let orig_path = std::env::var("PATH").unwrap_or_default();
    let path_with_fake = format!("{}:{orig_path}", bin_dir.display());

    // 1. Default off (no --notify, no JEESH_NOTIFY): no notification sent.
    let out = run_hook_with_stdin(
        &["hook", "Notification", "--pane", &pane],
        r#"{"hook_event_name":"Notification","message":"Claude needs your permission to use Bash"}"#,
        &runtime_dir,
        &path_with_fake,
        Some(&tmux),
        None,
    );
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");
    assert!(!log_file.exists());

    // 2. Working -> Waiting with --notify fires once with resolved project & clean approval text.
    let out = run_hook_with_stdin(
        &["hook", "PreToolUse", "--pane", &pane, "--notify"],
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash"}"#,
        &runtime_dir,
        &path_with_fake,
        Some(&tmux),
        None,
    );
    assert!(out.status.success());
    assert!(!log_file.exists(), "working status should not notify");

    let out = run_hook_with_stdin(
        &["hook", "Notification", "--pane", &pane, "--notify"],
        r#"{"hook_event_name":"Notification","message":"Claude needs your permission to use Bash"}"#,
        &runtime_dir,
        &path_with_fake,
        Some(&tmux),
        None,
    );
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");

    // 3. Repeated Waiting transition is deduplicated.
    let out = run_hook_with_stdin(
        &["hook", "Notification", "--pane", &pane, "--notify"],
        r#"{"hook_event_name":"Notification","message":"Claude needs your permission to use Bash"}"#,
        &runtime_dir,
        &path_with_fake,
        Some(&tmux),
        None,
    );
    assert!(out.status.success());

    // 4. Waiting -> Idle with JEESH_NOTIFY=1 fires clean Done notification without boilerplate.
    let out = run_hook_with_stdin(
        &["hook", "Stop", "--pane", &pane],
        r#"{"hookEventName":"Stop","terminationReason":"completed","lastUserInput":"Fix sidebar sort"}"#,
        &runtime_dir,
        &path_with_fake,
        Some(&tmux),
        Some("1"),
    );
    assert!(out.status.success());

    let log = fs::read_to_string(&log_file).unwrap();
    let invocations: Vec<&str> = log
        .split("===INVOCATION===\n")
        .filter(|s| !s.is_empty())
        .collect();
    assert_eq!(
        invocations.len(),
        2,
        "expected exactly 2 notifications (waiting + idle), got:\n{log}"
    );
    assert!(
        invocations[0].contains("ARG:-a\nARG:jeesh\nARG:-u\nARG:normal\nARG:keyboard · Needs approval\nARG:Approve Bash\nclaude · alerts:0"),
        "unexpected waiting notification:\n{}",
        invocations[0]
    );
    assert!(
        invocations[1].contains("ARG:-a\nARG:jeesh\nARG:-u\nARG:low\nARG:keyboard · Done\nARG:Fix sidebar sort\nagy · alerts:0"),
        "unexpected idle notification:\n{}",
        invocations[1]
    );
}

#[test]
fn hook_notify_degrades_gracefully_when_notify_send_and_tmux_missing() {
    let dir = std::env::temp_dir().join(format!("jeesh-notify-fallback-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let runtime_dir = dir.join("runtime");
    let empty_bin = dir.join("empty-bin");
    fs::create_dir_all(&empty_bin).unwrap();

    // Empty PATH means neither `notify-send` nor `tmux` can be spawned.
    let out = run_hook_with_stdin(
        &[
            "hook", "Stop", "--agent", "agy", "--pane", "%77", "--notify",
        ],
        r#"{"hookEventName":"Stop"}"#,
        &runtime_dir,
        empty_bin.to_str().unwrap(),
        None,
        None,
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "{}");
    assert!(runtime_dir.join("jeesh/%77.json").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hook_notify_falls_back_to_gdbus_when_notify_send_missing() {
    let dir = std::env::temp_dir().join(format!("jeesh-gdbus-fallback-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let runtime_dir = dir.join("runtime");
    let bin_dir = dir.join("bin");
    let log_file = dir.join("gdbus.log");
    write_fake_bin(&bin_dir, "gdbus", &log_file);

    // PATH only contains our fake `gdbus` (no `notify-send`).
    let out = run_hook_with_stdin(
        &["hook", "Notification", "--pane", "%88", "--notify"],
        r#"{"hook_event_name":"Notification","message":"Approve edit?"}"#,
        &runtime_dir,
        bin_dir.to_str().unwrap(),
        None,
        None,
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let log = fs::read_to_string(&log_file).unwrap();
    assert!(
        log.contains("org.freedesktop.Notifications.Notify")
            && log.contains("\"claude · Needs approval\"")
            && log.contains("\"Approve edit?\\n%88\""),
        "unexpected gdbus log: {log:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}
