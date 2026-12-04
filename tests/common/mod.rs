use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Isolated tmux server for integration tests.
///
/// Always passes `-L <unique_socket> -f /dev/null`, clears `TMUX` and `TMUX_PANE`,
/// and stores sockets in a per-instance temporary `TMUX_TMPDIR` so tests never
/// touch the user's live tmux server or config.
pub struct TestTmux {
    socket: String,
    tmpdir: PathBuf,
}

#[allow(dead_code)]
impl TestTmux {
    /// Start an isolated tmux server with an initial detached session (`main`).
    pub fn start() -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let socket = format!("jeesh-test-{pid}-{id}");

        // Keep TMUX_TMPDIR short to stay well within Linux's 108-byte AF_UNIX sun_path limit.
        let tmpdir = std::env::temp_dir().join(format!("jt-{pid}-{id}"));
        fs::create_dir_all(&tmpdir).expect("failed to create temporary TMUX_TMPDIR");

        let harness = Self { socket, tmpdir };
        harness.new_session("main", "sleep 300");
        harness
    }

    /// Socket name passed to `tmux -L`.
    pub fn socket(&self) -> &str {
        &self.socket
    }

    /// Temporary `TMUX_TMPDIR` holding the isolated server's socket.
    pub fn tmpdir(&self) -> &Path {
        &self.tmpdir
    }

    /// Build a `tmux` command targeting only this isolated server.
    pub fn command(&self) -> Command {
        tmux_command(&self.socket, &self.tmpdir)
    }

    /// Execute a tmux subcommand and return raw `Output`.
    pub fn try_run(&self, args: &[&str]) -> Output {
        self.command()
            .args(args)
            .output()
            .expect("failed to spawn tmux binary")
    }

    /// Execute a tmux subcommand, panicking on non-zero exit, and return stdout.
    pub fn run(&self, args: &[&str]) -> String {
        let output = self.try_run(args);
        assert!(
            output.status.success(),
            "tmux {:?} failed (status {:?}): {}",
            args,
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// Create a detached session running `cmd` and return its initial pane ID (e.g. `%0`).
    pub fn new_session(&self, name: &str, cmd: &str) -> String {
        self.run(&[
            "new-session",
            "-d",
            "-s",
            name,
            "-P",
            "-F",
            "#{pane_id}",
            cmd,
        ])
        .trim()
        .to_string()
    }

    /// Create a detached session starting in `dir` running `cmd` and return its pane ID.
    pub fn new_session_in(&self, name: &str, dir: &Path, cmd: &str) -> String {
        let dir_str = dir.to_str().expect("valid UTF-8 directory path");
        self.run(&[
            "new-session",
            "-d",
            "-s",
            name,
            "-c",
            dir_str,
            "-P",
            "-F",
            "#{pane_id}",
            cmd,
        ])
        .trim()
        .to_string()
    }

    /// Create a detached window inside `session` running `cmd` and return its pane ID.
    pub fn new_window(&self, session: &str, cmd: &str) -> String {
        self.run(&[
            "new-window",
            "-d",
            "-t",
            session,
            "-P",
            "-F",
            "#{pane_id}",
            cmd,
        ])
        .trim()
        .to_string()
    }

    /// Create a detached window inside `session` starting in `dir` running `cmd`.
    pub fn new_window_in(&self, session: &str, dir: &Path, cmd: &str) -> String {
        let dir_str = dir.to_str().expect("valid UTF-8 directory path");
        self.run(&[
            "new-window",
            "-d",
            "-t",
            session,
            "-c",
            dir_str,
            "-P",
            "-F",
            "#{pane_id}",
            cmd,
        ])
        .trim()
        .to_string()
    }

    /// List all panes across all sessions on the isolated server using `format`.
    pub fn list_panes(&self, format: &str) -> Vec<String> {
        self.run(&["list-panes", "-a", "-F", format])
            .lines()
            .map(ToOwned::to_owned)
            .collect()
    }
}

impl Drop for TestTmux {
    fn drop(&mut self) {
        let _ = tmux_command(&self.socket, &self.tmpdir)
            .arg("kill-server")
            .output();
        let _ = fs::remove_dir_all(&self.tmpdir);
    }
}

/// Build an isolated `tmux` command for a specific socket and `TMUX_TMPDIR`.
pub fn tmux_command(socket: &str, tmpdir: &Path) -> Command {
    let mut cmd = Command::new("tmux");
    cmd.env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .env("TMUX_TMPDIR", tmpdir)
        .args(["-L", socket, "-f", "/dev/null"]);
    cmd
}
