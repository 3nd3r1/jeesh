use std::process::Command;

fn jeesh() -> Command {
    Command::new(env!("CARGO_BIN_EXE_jeesh"))
}

#[test]
fn help_and_version_succeed() {
    let help = jeesh().arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("hook"));
    assert!(stdout.contains("list"));
    assert!(stdout.contains("capture"));
    assert!(stdout.contains("send"));

    let version = jeesh().arg("--version").output().unwrap();
    assert!(version.status.success());
    let version_out = String::from_utf8_lossy(&version.stdout);
    assert_eq!(version_out.trim(), format!("jeesh {}", jeesh::VERSION));
}

#[test]
fn stubs_parse_and_report_unimplemented() {
    let cases: &[(&[&str], &str)] = &[
        (&[], "interactive TUI"),
        (&["hook", "Stop"], "`hook` command"),
        (&["list", "--json"], "`list` command"),
        (&["capture", "%1"], "`capture` command"),
        (&["send", "%1", "hello"], "`send` command"),
    ];

    for (args, expected) in cases {
        let output = jeesh().args(*args).output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(1),
            "args {args:?} should exit with code 1"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected) && stderr.contains("not implemented yet"),
            "unexpected stderr for {args:?}: {stderr}"
        );
    }
}

#[test]
fn invalid_usage_exits_with_code_2() {
    let output = jeesh().arg("not-a-command").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"));
}
