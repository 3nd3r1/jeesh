//! Tmux client wrapper and pane discovery parser.
//!
//! `jeesh` stays a guest in the existing tmux server: it only queries panes via
//! `tmux list-panes -a` and never mutates global tmux options or hooks.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::agent::{AgentKind, PaneInfo};
use crate::state::validate_pane_id;
use crate::{Error, Result};

/// Named tmux paste buffer used for bracketed prompt pasting.
pub const PASTE_BUFFER_NAME: &str = "jeesh";

/// Common approval, navigation, scroll, and interrupt control keys for target agent panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKey {
    Accept,
    Reject,
    Interrupt,
    Up,
    Down,
    Choice(u8),
    PageUp,
    PageDown,
    ScrollBottom,
}

impl ControlKey {
    /// Construct a numbered permission-menu option (`1`..=`9`).
    #[must_use]
    pub const fn choice(number: u8) -> Option<Self> {
        match number {
            1..=9 => Some(Self::Choice(number)),
            _ => None,
        }
    }

    /// Construct a numbered permission-menu option from an ASCII digit (`'1'`..=`'9'`).
    #[must_use]
    pub const fn from_digit(ch: char) -> Option<Self> {
        match ch {
            '1'..='9' => Some(Self::Choice((ch as u8) - b'0')),
            _ => None,
        }
    }

    /// Return the tmux `send-keys` key name for this control action.
    #[must_use]
    pub const fn as_tmux_key(self) -> &'static str {
        match self {
            Self::Accept => "Enter",
            Self::Reject => "Escape",
            Self::Interrupt => "C-c",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Choice(1) => "1",
            Self::Choice(2) => "2",
            Self::Choice(3) => "3",
            Self::Choice(4) => "4",
            Self::Choice(5) => "5",
            Self::Choice(6) => "6",
            Self::Choice(7) => "7",
            Self::Choice(8) => "8",
            Self::Choice(9) => "9",
            Self::Choice(_) => "",
            Self::PageUp => "PPage",
            Self::PageDown => "NPage",
            Self::ScrollBottom => "C-End",
        }
    }

    /// Whether this control key is a viewport scroll action (forwarded silently).
    #[must_use]
    pub const fn is_scroll(self) -> bool {
        matches!(self, Self::PageUp | Self::PageDown | Self::ScrollBottom)
    }

    /// Match semantic aliases (case-insensitive) to a [`ControlKey`].
    #[must_use]
    pub fn from_alias(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "accept" | "yes" | "enter" => Some(Self::Accept),
            "reject" | "no" | "esc" | "escape" => Some(Self::Reject),
            "interrupt" | "cancel" | "ctrl-c" | "c-c" => Some(Self::Interrupt),
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            "1" => Some(Self::Choice(1)),
            "2" => Some(Self::Choice(2)),
            "3" => Some(Self::Choice(3)),
            "4" => Some(Self::Choice(4)),
            "5" => Some(Self::Choice(5)),
            "6" => Some(Self::Choice(6)),
            "7" => Some(Self::Choice(7)),
            "8" => Some(Self::Choice(8)),
            "9" => Some(Self::Choice(9)),
            "pageup" | "pgup" | "ppage" => Some(Self::PageUp),
            "pagedown" | "pgdn" | "npage" => Some(Self::PageDown),
            "scroll-bottom" | "c-end" | "ctrl-end" => Some(Self::ScrollBottom),
            _ => None,
        }
    }
}

/// Resolve a user-supplied key name or semantic alias into a validated tmux key string.
pub fn resolve_key_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(Error::Parse("key name cannot be empty".to_string()));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(Error::Parse(format!(
            "key name cannot contain whitespace: {raw:?}"
        )));
    }
    if let Some(control) = ControlKey::from_alias(trimmed) {
        return Ok(control.as_tmux_key().to_string());
    }
    Ok(trimmed.to_string())
}

/// Printable ASCII separator survives `LC_ALL=C` (where tmux replaces control chars
/// including `\t` and `\x1f` with `_`) and avoids collisions with `|` or spaces.
pub const FIELD_SEPARATOR: &str = "::jeesh::";

/// Format string passed to `tmux list-panes -a -F`.
///
/// `#{pane_title}` is placed last so `splitn(10, FIELD_SEPARATOR)` preserves arbitrary
/// pane titles verbatim.
pub const LIST_PANES_FORMAT: &str = concat!(
    "#{pane_id}::jeesh::",
    "#{session_name}::jeesh::",
    "#{window_index}::jeesh::",
    "#{window_name}::jeesh::",
    "#{pane_current_command}::jeesh::",
    "#{pane_pid}::jeesh::",
    "#{pane_current_path}::jeesh::",
    "#{window_activity}::jeesh::",
    "#{alternate_on}::jeesh::",
    "#{pane_title}",
);

/// Format string passed to `tmux list-sessions -F`.
pub const LIST_SESSIONS_FORMAT: &str = "#{session_name}::jeesh::#{session_path}";

/// Format string passed to `tmux display-message -p -t <pane_id>` to inspect whether
/// a pane is currently focused by an attached tmux client and resolve its session/window,
/// working directory, and pane title.
///
/// `#{pane_title}` is placed last so `splitn(7, FIELD_SEPARATOR)` preserves arbitrary
/// pane titles verbatim.
pub const PANE_ACTIVITY_FORMAT: &str = concat!(
    "#{session_name}::jeesh::",
    "#{window_index}::jeesh::",
    "#{session_attached}::jeesh::",
    "#{window_active}::jeesh::",
    "#{pane_active}::jeesh::",
    "#{pane_current_path}::jeesh::",
    "#{pane_title}",
);

/// Summary metadata for an existing tmux session.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SessionInfo {
    pub name: String,
    pub path: String,
}

/// Active/attached visibility and context metadata for a single tmux pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneActivity {
    pub session_name: String,
    pub window_index: u32,
    pub is_active_attached: bool,
    pub cwd: String,
    pub pane_title: String,
}

impl PaneActivity {
    /// Compact `session:window` target string for user-facing alerts.
    #[must_use]
    pub fn target(&self) -> String {
        format!("{}:{}", self.session_name, self.window_index)
    }
}

/// Validate a tmux session name before passing it as a target to `tmux new-window`.
pub fn validate_session_name(session: &str) -> Result<()> {
    let trimmed = session.trim();
    if trimmed.is_empty() || trimmed != session {
        return Err(Error::Parse(format!(
            "invalid tmux session name: {session:?}"
        )));
    }
    if session.starts_with('-')
        || session.contains(':')
        || session.contains('.')
        || session.chars().any(char::is_control)
    {
        return Err(Error::Parse(format!(
            "invalid tmux session name: {session:?}"
        )));
    }
    Ok(())
}

/// Optional environment variable to target a specific tmux socket (useful for tests).
pub const TMUX_SOCKET_ENV: &str = "JEESH_TMUX_SOCKET";

/// Client for running tmux commands against the ambient server or an isolated socket.
#[derive(Debug, Clone, Default)]
pub struct TmuxClient {
    socket: Option<String>,
    tmpdir: Option<PathBuf>,
    clear_ambient_tmux: bool,
}

impl TmuxClient {
    /// Target the ambient tmux server, honoring optional `JEESH_TMUX_SOCKET`.
    #[must_use]
    pub fn ambient() -> Self {
        let socket = std::env::var(TMUX_SOCKET_ENV)
            .ok()
            .filter(|value| !value.trim().is_empty());
        let clear_ambient_tmux = socket.is_some();
        Self {
            socket,
            tmpdir: None,
            clear_ambient_tmux,
        }
    }

    /// Target an isolated tmux socket (e.g. `tmux -L jeesh-test-...`) with `$TMUX` cleared.
    #[must_use]
    pub fn for_socket(socket: impl Into<String>, tmpdir: Option<PathBuf>) -> Self {
        Self {
            socket: Some(socket.into()),
            tmpdir,
            clear_ambient_tmux: true,
        }
    }

    /// Build the argument vector for `tmux list-panes -a`.
    #[must_use]
    pub fn list_panes_args(&self) -> Vec<String> {
        let mut args = self.socket_prefix();
        args.extend([
            "list-panes".to_string(),
            "-a".to_string(),
            "-F".to_string(),
            LIST_PANES_FORMAT.to_string(),
        ]);
        args
    }

    /// Build the argument vector for `tmux capture-pane -ep -t <pane_id>`.
    pub fn capture_pane_args(&self, pane_id: &str) -> Result<Vec<String>> {
        self.capture_pane_history_args(pane_id, 0)
    }

    /// Build the argument vector for `tmux capture-pane -ep [-S -<history_lines>] -t <pane_id>`.
    pub fn capture_pane_history_args(
        &self,
        pane_id: &str,
        history_lines: usize,
    ) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend(["capture-pane".to_string(), "-ep".to_string()]);
        if history_lines > 0 {
            args.extend(["-S".to_string(), format!("-{history_lines}")]);
        }
        args.extend(["-t".to_string(), pane_id.to_string()]);
        Ok(args)
    }

    /// Build the argument vector for `tmux load-buffer -b jeesh -`.
    #[must_use]
    pub fn load_buffer_args(&self) -> Vec<String> {
        let mut args = self.socket_prefix();
        args.extend([
            "load-buffer".to_string(),
            "-b".to_string(),
            PASTE_BUFFER_NAME.to_string(),
            "-".to_string(),
        ]);
        args
    }

    /// Build the argument vector for `tmux paste-buffer -d -p -b jeesh -t <pane_id>`.
    pub fn paste_buffer_args(&self, pane_id: &str) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend([
            "paste-buffer".to_string(),
            "-d".to_string(),
            "-p".to_string(),
            "-b".to_string(),
            PASTE_BUFFER_NAME.to_string(),
            "-t".to_string(),
            pane_id.to_string(),
        ]);
        Ok(args)
    }

    /// Build the argument vector for `tmux delete-buffer -b jeesh`.
    #[must_use]
    pub fn delete_buffer_args(&self) -> Vec<String> {
        let mut args = self.socket_prefix();
        args.extend([
            "delete-buffer".to_string(),
            "-b".to_string(),
            PASTE_BUFFER_NAME.to_string(),
        ]);
        args
    }

    /// Build the argument vector for `tmux send-keys -t <pane_id> <key>`.
    pub fn send_keys_args(&self, pane_id: &str, key: &str) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let resolved = resolve_key_name(key)?;
        let mut args = self.socket_prefix();
        args.extend([
            "send-keys".to_string(),
            "-t".to_string(),
            pane_id.to_string(),
            resolved,
        ]);
        Ok(args)
    }

    /// Build the argument vector for `tmux switch-client -t <pane_id>`.
    pub fn switch_client_args(&self, pane_id: &str) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend([
            "switch-client".to_string(),
            "-t".to_string(),
            pane_id.to_string(),
        ]);
        Ok(args)
    }

    /// Build the argument vector for `tmux kill-pane -t <pane_id>`.
    pub fn kill_pane_args(&self, pane_id: &str) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend([
            "kill-pane".to_string(),
            "-t".to_string(),
            pane_id.to_string(),
        ]);
        Ok(args)
    }

    /// Build the argument vector for `tmux list-sessions -F <LIST_SESSIONS_FORMAT>`.
    #[must_use]
    pub fn list_sessions_args(&self) -> Vec<String> {
        let mut args = self.socket_prefix();
        args.extend([
            "list-sessions".to_string(),
            "-F".to_string(),
            LIST_SESSIONS_FORMAT.to_string(),
        ]);
        args
    }

    /// Build the argument vector for
    /// `tmux new-window -d -t <session> [-c <cwd>] -P -F #{pane_id} <command>`.
    pub fn new_window_args(
        &self,
        session: &str,
        command: &str,
        cwd: Option<&str>,
    ) -> Result<Vec<String>> {
        validate_session_name(session)?;
        if command.trim().is_empty() {
            return Err(Error::Parse("window command cannot be empty".to_string()));
        }
        let mut args = self.socket_prefix();
        args.extend([
            "new-window".to_string(),
            "-d".to_string(),
            "-t".to_string(),
            session.to_string(),
        ]);
        if let Some(dir) = cwd.filter(|path| !path.trim().is_empty()) {
            args.extend(["-c".to_string(), dir.to_string()]);
        }
        args.extend([
            "-P".to_string(),
            "-F".to_string(),
            "#{pane_id}".to_string(),
            command.to_string(),
        ]);
        Ok(args)
    }

    /// Resolve a valid working directory for `session`.
    ///
    /// Prefers the target session's `#{session_path}` when it exists on disk, falling
    /// back to an existing pane's `#{pane_current_path}` in that session. Returns `None`
    /// when no valid directory is available so spawning degrades gracefully.
    #[must_use]
    pub fn resolve_session_dir(&self, session: &str) -> Option<String> {
        let sessions = self.list_sessions().ok().unwrap_or_default();
        if let Some(dir) = select_session_dir(session, &sessions, &[], Path::is_dir) {
            return Some(dir);
        }
        let panes = self.list_panes().ok().unwrap_or_default();
        select_session_dir(session, &sessions, &panes, Path::is_dir)
    }

    /// Query all existing tmux sessions sorted deterministically by name.
    ///
    /// Returns an empty vector when no tmux server is currently running.
    pub fn list_sessions(&self) -> Result<Vec<SessionInfo>> {
        let output = self.command(&self.list_sessions_args()).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if is_no_server_error(&stderr) {
                return Ok(Vec::new());
            }
            return Err(Error::Tmux(stderr.trim().to_string()));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        parse_list_sessions_output(&stdout)
    }

    /// Spawn a new detached window running `command` in `session`, optionally
    /// starting in `cwd`, and return its `%pane_id`.
    pub fn spawn_window_in(
        &self,
        session: &str,
        command: &str,
        cwd: Option<&str>,
    ) -> Result<String> {
        let args = self.new_window_args(session, command, cwd)?;
        let output = self.command(&args).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }
        let pane_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
        validate_pane_id(&pane_id)?;
        Ok(pane_id)
    }

    /// Spawn a new detached window running `command` in `session`, starting in the
    /// target session's directory when available, and return its `%pane_id`.
    pub fn spawn_window(&self, session: &str, command: &str) -> Result<String> {
        validate_session_name(session)?;
        if command.trim().is_empty() {
            return Err(Error::Parse("window command cannot be empty".to_string()));
        }
        let cwd = self.resolve_session_dir(session);
        self.spawn_window_in(session, command, cwd.as_deref())
    }

    /// Spawn a new `claude` or `agy` window inside an existing tmux session.
    pub fn spawn_agent_window(&self, session: &str, agent: AgentKind) -> Result<String> {
        self.spawn_window(session, agent.as_str())
    }

    /// Build the argument vector for `tmux display-message -p -t <pane_id> <PANE_ACTIVITY_FORMAT>`.
    pub fn pane_activity_args(&self, pane_id: &str) -> Result<Vec<String>> {
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend([
            "display-message".to_string(),
            "-p".to_string(),
            "-t".to_string(),
            pane_id.to_string(),
            PANE_ACTIVITY_FORMAT.to_string(),
        ]);
        Ok(args)
    }

    /// Inspect a single pane's session/window and whether an attached client is
    /// currently focused on it.
    pub fn pane_activity(&self, pane_id: &str) -> Result<PaneActivity> {
        let args = self.pane_activity_args(pane_id)?;
        let output = self.command(&args).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        parse_pane_activity_line(stdout.trim())
    }

    /// Query all live panes across all sessions.
    ///
    /// Returns an empty vector when no tmux server is currently running.
    pub fn list_panes(&self) -> Result<Vec<PaneInfo>> {
        let output = self.command(&self.list_panes_args()).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if is_no_server_error(&stderr) {
                return Ok(Vec::new());
            }
            return Err(Error::Tmux(stderr.trim().to_string()));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        parse_list_panes_output(&stdout)
    }

    /// Query live panes classified as supported agents (`claude`, `agy`).
    pub fn list_agent_panes(&self) -> Result<Vec<PaneInfo>> {
        Ok(self
            .list_panes()?
            .into_iter()
            .filter(|pane| pane.agent.is_some())
            .collect())
    }

    /// Capture the current ANSI-colored screen contents of `pane_id`.
    pub fn capture_pane(&self, pane_id: &str) -> Result<String> {
        self.capture_pane_with_history(pane_id, 0)
    }

    /// Capture ANSI-colored contents of `pane_id`, including up to `history_lines`
    /// lines of tmux scrollback above the visible viewport.
    pub fn capture_pane_with_history(&self, pane_id: &str, history_lines: usize) -> Result<String> {
        let args = self.capture_pane_history_args(pane_id, history_lines)?;
        let output = self.command(&args).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Send prompt text to `pane_id` using a named tmux buffer with bracketed paste,
    /// followed by `Enter`. Deletes the named buffer immediately after pasting.
    pub fn send_prompt(&self, pane_id: &str, text: &str) -> Result<()> {
        validate_pane_id(pane_id)?;
        if text.is_empty() {
            return Err(Error::Parse("prompt text cannot be empty".to_string()));
        }

        let load_args = self.load_buffer_args();
        let paste_args = self.paste_buffer_args(pane_id)?;
        let enter_args = self.send_keys_args(pane_id, ControlKey::Accept.as_tmux_key())?;

        // 1. Load prompt bytes into the named `jeesh` paste buffer via stdin.
        let mut child = self
            .command(&load_args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let load_out = child.wait_with_output()?;
        if !load_out.status.success() {
            let stderr = String::from_utf8_lossy(&load_out.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }

        // 2. Bracketed-paste and atomically delete the buffer (`-d -p`).
        let paste_out = self.command(&paste_args).output()?;
        if !paste_out.status.success() {
            // Best-effort cleanup so a failed paste never leaks the `jeesh` buffer.
            let _ = self.command(&self.delete_buffer_args()).output();
            let stderr = String::from_utf8_lossy(&paste_out.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }

        // 3. Submit the pasted prompt with Enter.
        self.run_checked(&enter_args)
    }

    /// Send a typed approval, navigation, or interrupt key to `pane_id`.
    pub fn send_control_key(&self, pane_id: &str, key: ControlKey) -> Result<()> {
        self.send_key(pane_id, key.as_tmux_key())
    }

    /// Send a key name (or semantic alias like `accept`/`reject`/`interrupt`) to `pane_id`.
    pub fn send_key(&self, pane_id: &str, key: &str) -> Result<()> {
        let args = self.send_keys_args(pane_id, key)?;
        self.run_checked(&args)
    }

    /// Switch the active tmux client directly to `pane_id`.
    pub fn jump_to_pane(&self, pane_id: &str) -> Result<()> {
        let args = self.switch_client_args(pane_id)?;
        self.run_checked(&args)
    }

    /// Close/kill `pane_id` inside its tmux server.
    pub fn kill_pane(&self, pane_id: &str) -> Result<()> {
        let args = self.kill_pane_args(pane_id)?;
        self.run_checked(&args)
    }

    fn run_checked(&self, args: &[String]) -> Result<()> {
        let output = self.command(args).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }
        Ok(())
    }

    fn socket_prefix(&self) -> Vec<String> {
        match &self.socket {
            Some(socket) => vec!["-L".to_string(), socket.clone()],
            None => Vec::new(),
        }
    }

    fn command(&self, args: &[String]) -> Command {
        let mut cmd = Command::new("tmux");
        if self.clear_ambient_tmux {
            cmd.env_remove("TMUX").env_remove("TMUX_PANE");
        }
        if let Some(tmpdir) = &self.tmpdir {
            cmd.env("TMUX_TMPDIR", tmpdir);
        }
        cmd.args(args);
        cmd
    }
}

/// Parse the stdout of `tmux display-message -p -t <pane_id> <PANE_ACTIVITY_FORMAT>`.
pub fn parse_pane_activity_line(line: &str) -> Result<PaneActivity> {
    let fields: Vec<&str> = line.splitn(7, FIELD_SEPARATOR).collect();
    if fields.len() != 7 {
        return Err(Error::Parse(format!(
            "expected 7 fields in tmux pane activity row, got {}: {line:?}",
            fields.len()
        )));
    }
    let session_name = fields[0].to_string();
    let window_index = fields[1]
        .parse::<u32>()
        .map_err(|err| Error::Parse(format!("invalid window_index {:?}: {err}", fields[1])))?;
    let session_attached = fields[2].parse::<u32>().unwrap_or(0);
    let window_active = fields[3] == "1";
    let pane_active = fields[4] == "1";
    let cwd = fields[5].to_string();
    let pane_title = fields[6].to_string();
    Ok(PaneActivity {
        session_name,
        window_index,
        is_active_attached: session_attached > 0 && window_active && pane_active,
        cwd,
        pane_title,
    })
}

/// Parse the stdout of `tmux list-sessions -F <LIST_SESSIONS_FORMAT>`.
pub fn parse_list_sessions_output(stdout: &str) -> Result<Vec<SessionInfo>> {
    let mut sessions = Vec::new();
    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.splitn(2, FIELD_SEPARATOR).collect();
        if fields.len() != 2 {
            return Err(Error::Parse(format!(
                "expected 2 fields in tmux session row, got {}: {line:?}",
                fields.len()
            )));
        }
        sessions.push(SessionInfo {
            name: fields[0].to_string(),
            path: fields[1].to_string(),
        });
    }
    sessions.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sessions)
}

/// Parse the stdout of `tmux list-panes -a -F <LIST_PANES_FORMAT>`.
pub fn parse_list_panes_output(stdout: &str) -> Result<Vec<PaneInfo>> {
    let mut panes = Vec::new();
    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }
        panes.push(parse_pane_line(line)?);
    }
    Ok(panes)
}

/// Parse a single formatted pane line from `tmux list-panes -a`.
pub fn parse_pane_line(line: &str) -> Result<PaneInfo> {
    let fields: Vec<&str> = line.splitn(10, FIELD_SEPARATOR).collect();
    if fields.len() != 10 {
        return Err(Error::Parse(format!(
            "expected 10 fields in tmux pane row, got {}: {line:?}",
            fields.len()
        )));
    }

    let pane_id = fields[0].to_string();
    let session_name = fields[1].to_string();
    let window_index = fields[2]
        .parse::<u32>()
        .map_err(|err| Error::Parse(format!("invalid window_index {:?}: {err}", fields[2])))?;
    let window_name = fields[3].to_string();
    let command = fields[4].to_string();
    let pid = fields[5]
        .parse::<u32>()
        .map_err(|err| Error::Parse(format!("invalid pane_pid {:?}: {err}", fields[5])))?;
    let cwd = fields[6].to_string();
    let window_activity = fields[7].trim().parse::<u64>().ok().filter(|&ts| ts > 0);
    let alternate_screen = fields[8].trim() == "1";
    let title = fields[9].to_string();
    let agent = AgentKind::from_command(&command);

    Ok(PaneInfo {
        pane_id,
        session_name,
        window_index,
        window_name,
        command,
        cwd,
        title,
        pid,
        window_activity,
        alternate_screen,
        agent,
    })
}

/// Pick a valid working directory for `session` from discovered tmux sessions and panes.
///
/// Prefers the exact-matching session's `#{session_path}` when `is_dir` accepts it, then
/// falls back to the most recently active pane's `#{pane_current_path}` in `session`.
fn select_session_dir<F>(
    session: &str,
    sessions: &[SessionInfo],
    panes: &[PaneInfo],
    is_dir: F,
) -> Option<String>
where
    F: Fn(&Path) -> bool,
{
    let valid = |path: &str| !path.trim().is_empty() && is_dir(Path::new(path));

    if let Some(info) = sessions.iter().find(|s| s.name == session)
        && valid(&info.path)
    {
        return Some(info.path.clone());
    }

    panes
        .iter()
        .enumerate()
        .filter(|(_, pane)| pane.session_name == session && valid(&pane.cwd))
        .max_by_key(|(idx, pane)| (pane.window_activity.unwrap_or(0), std::cmp::Reverse(*idx)))
        .map(|(_, pane)| pane.cwd.clone())
}

/// Detect tmux stderr messages that simply mean no server is running on the socket.
#[must_use]
pub fn is_no_server_error(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("no server running")
        || lower.contains("no such file or directory")
        || lower.contains("connection refused")
        || lower.contains("can't find session")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ambient_and_socket_list_panes_args() {
        let ambient = TmuxClient::default();
        assert_eq!(
            ambient.list_panes_args(),
            vec!["list-panes", "-a", "-F", LIST_PANES_FORMAT]
        );

        let isolated = TmuxClient::for_socket("jeesh-test-1", None);
        assert_eq!(
            isolated.list_panes_args(),
            vec![
                "-L",
                "jeesh-test-1",
                "list-panes",
                "-a",
                "-F",
                LIST_PANES_FORMAT
            ]
        );
    }

    #[test]
    fn builds_capture_pane_args_and_validates_pane_id() {
        let ambient = TmuxClient::default();
        assert_eq!(
            ambient.capture_pane_args("%12").unwrap(),
            vec!["capture-pane", "-ep", "-t", "%12"]
        );

        let isolated = TmuxClient::for_socket("jeesh-test-1", None);
        assert_eq!(
            isolated.capture_pane_args("%7").unwrap(),
            vec!["-L", "jeesh-test-1", "capture-pane", "-ep", "-t", "%7"]
        );
        assert_eq!(
            isolated.capture_pane_history_args("%7", 500).unwrap(),
            vec![
                "-L",
                "jeesh-test-1",
                "capture-pane",
                "-ep",
                "-S",
                "-500",
                "-t",
                "%7"
            ]
        );

        assert!(ambient.capture_pane_args("not-a-pane").is_err());
        assert!(ambient.capture_pane_args("").is_err());
    }

    #[test]
    fn builds_send_and_jump_args_and_resolves_key_aliases() {
        let ambient = TmuxClient::default();
        assert_eq!(
            ambient.load_buffer_args(),
            vec!["load-buffer", "-b", "jeesh", "-"]
        );
        assert_eq!(
            ambient.paste_buffer_args("%10").unwrap(),
            vec!["paste-buffer", "-d", "-p", "-b", "jeesh", "-t", "%10"]
        );
        assert_eq!(
            ambient.send_keys_args("%10", "accept").unwrap(),
            vec!["send-keys", "-t", "%10", "Enter"]
        );
        assert_eq!(
            ambient.send_keys_args("%10", "reject").unwrap(),
            vec!["send-keys", "-t", "%10", "Escape"]
        );
        assert_eq!(
            ambient.send_keys_args("%10", "interrupt").unwrap(),
            vec!["send-keys", "-t", "%10", "C-c"]
        );
        assert_eq!(
            ambient.send_keys_args("%10", "Down").unwrap(),
            vec!["send-keys", "-t", "%10", "Down"]
        );
        assert_eq!(
            ambient.send_keys_args("%10", "2").unwrap(),
            vec!["send-keys", "-t", "%10", "2"]
        );
        assert_eq!(ControlKey::choice(1), Some(ControlKey::Choice(1)));
        assert_eq!(ControlKey::choice(9), Some(ControlKey::Choice(9)));
        assert_eq!(ControlKey::choice(0), None);
        assert_eq!(ControlKey::choice(10), None);
        assert_eq!(ControlKey::from_digit('3'), Some(ControlKey::Choice(3)));
        assert_eq!(ControlKey::from_digit('0'), None);
        assert_eq!(ControlKey::from_alias("4"), Some(ControlKey::Choice(4)));
        assert_eq!(ControlKey::Choice(4).as_tmux_key(), "4");
        assert_eq!(ControlKey::Choice(0).as_tmux_key(), "");
        assert_eq!(
            ambient.switch_client_args("%10").unwrap(),
            vec!["switch-client", "-t", "%10"]
        );
        assert_eq!(
            ambient.kill_pane_args("%10").unwrap(),
            vec!["kill-pane", "-t", "%10"]
        );

        let isolated = TmuxClient::for_socket("jeesh-test-9", None);
        assert_eq!(
            isolated.load_buffer_args(),
            vec!["-L", "jeesh-test-9", "load-buffer", "-b", "jeesh", "-"]
        );
        assert_eq!(
            isolated.paste_buffer_args("%2").unwrap(),
            vec![
                "-L",
                "jeesh-test-9",
                "paste-buffer",
                "-d",
                "-p",
                "-b",
                "jeesh",
                "-t",
                "%2"
            ]
        );
        assert_eq!(
            isolated.switch_client_args("%2").unwrap(),
            vec!["-L", "jeesh-test-9", "switch-client", "-t", "%2"]
        );
        assert_eq!(
            isolated.kill_pane_args("%2").unwrap(),
            vec!["-L", "jeesh-test-9", "kill-pane", "-t", "%2"]
        );

        assert!(ambient.send_keys_args("%10", "").is_err());
        assert!(ambient.send_keys_args("%10", "two words").is_err());
        assert!(ambient.paste_buffer_args("bad").is_err());
        assert!(ambient.switch_client_args("bad").is_err());
        assert!(ambient.kill_pane_args("bad").is_err());
    }

    #[test]
    fn parses_panes_with_pipes_spaces_tabs_and_empty_titles() {
        let raw = format!(
            "%12{s}keyboard{s}4{s}zsh{s}claude{s}7636{s}/home/ender/my project{s}1775000123{s}1{s}✳ fix | pipe\t& spaces\n\
             %7{s}jeesh{s}4{s}work{s}agy{s}6770{s}/home/ender/coding/jeesh{s}{s}0{s}\n\
             %0{s}dotfiles{s}1{s}zsh{s}zsh{s}6559{s}/home/ender/dotfiles{s}0{s}0{s}~/dotfiles\n",
            s = FIELD_SEPARATOR
        );

        let panes = parse_list_panes_output(&raw).unwrap();
        assert_eq!(panes.len(), 3);

        assert_eq!(panes[0].pane_id, "%12");
        assert_eq!(panes[0].session_name, "keyboard");
        assert_eq!(panes[0].window_index, 4);
        assert_eq!(panes[0].window_name, "zsh");
        assert_eq!(panes[0].command, "claude");
        assert_eq!(panes[0].cwd, "/home/ender/my project");
        assert_eq!(panes[0].window_activity, Some(1_775_000_123));
        assert!(panes[0].alternate_screen);
        assert_eq!(panes[0].title, "✳ fix | pipe\t& spaces");
        assert_eq!(panes[0].pid, 7636);
        assert_eq!(panes[0].agent, Some(AgentKind::Claude));

        assert_eq!(panes[1].pane_id, "%7");
        assert_eq!(panes[1].window_activity, None);
        assert!(!panes[1].alternate_screen);
        assert_eq!(panes[1].title, "");
        assert_eq!(panes[1].agent, Some(AgentKind::Agy));

        assert_eq!(panes[2].pane_id, "%0");
        assert_eq!(panes[2].window_activity, None);
        assert!(!panes[2].alternate_screen);
        assert_eq!(panes[2].agent, None);
    }

    #[test]
    fn rejects_malformed_pane_lines() {
        assert!(parse_pane_line("too|few|fields").is_err());

        let bad_pid = format!(
            "%1{s}main{s}0{s}w{s}agy{s}not-a-pid{s}/tmp{s}1700000000{s}0{s}t",
            s = FIELD_SEPARATOR
        );
        assert!(parse_pane_line(&bad_pid).is_err());
    }

    #[test]
    fn detects_no_server_running_messages() {
        assert!(is_no_server_error(
            "no server running on /tmp/tmux-1000/default\n"
        ));
        assert!(is_no_server_error(
            "error connecting to /tmp/jt-1/tmux-1000/jeesh-test (No such file or directory)\n"
        ));
        assert!(!is_no_server_error("unknown command: bogus\n"));
    }

    #[test]
    fn parses_list_sessions_sorted_and_rejects_malformed() {
        let raw = format!(
            "zeta{s}/home/ender/zeta\nalpha{s}/home/ender/my project\n",
            s = FIELD_SEPARATOR
        );
        let sessions = parse_list_sessions_output(&raw).unwrap();
        assert_eq!(
            sessions,
            vec![
                SessionInfo {
                    name: "alpha".to_string(),
                    path: "/home/ender/my project".to_string(),
                },
                SessionInfo {
                    name: "zeta".to_string(),
                    path: "/home/ender/zeta".to_string(),
                },
            ]
        );
        assert!(parse_list_sessions_output("malformed-row").is_err());
    }

    #[test]
    fn builds_list_sessions_and_new_window_args_and_validates_session() {
        let ambient = TmuxClient::default();
        assert_eq!(
            ambient.list_sessions_args(),
            vec!["list-sessions", "-F", LIST_SESSIONS_FORMAT]
        );
        assert_eq!(
            ambient.new_window_args("jeesh", "claude", None).unwrap(),
            vec![
                "new-window",
                "-d",
                "-t",
                "jeesh",
                "-P",
                "-F",
                "#{pane_id}",
                "claude"
            ]
        );
        assert_eq!(
            ambient
                .new_window_args("jeesh", "claude", Some("/home/ender/my project"))
                .unwrap(),
            vec![
                "new-window",
                "-d",
                "-t",
                "jeesh",
                "-c",
                "/home/ender/my project",
                "-P",
                "-F",
                "#{pane_id}",
                "claude"
            ]
        );
        // Empty/whitespace-only cwd is ignored gracefully.
        assert_eq!(
            ambient
                .new_window_args("jeesh", "claude", Some("   "))
                .unwrap(),
            vec![
                "new-window",
                "-d",
                "-t",
                "jeesh",
                "-P",
                "-F",
                "#{pane_id}",
                "claude"
            ]
        );

        let isolated = TmuxClient::for_socket("jeesh-test", None);
        assert_eq!(
            isolated
                .new_window_args("work", "agy", Some("/srv/work"))
                .unwrap(),
            vec![
                "-L",
                "jeesh-test",
                "new-window",
                "-d",
                "-t",
                "work",
                "-c",
                "/srv/work",
                "-P",
                "-F",
                "#{pane_id}",
                "agy"
            ]
        );

        assert!(ambient.new_window_args("", "claude", None).is_err());
        assert!(ambient.new_window_args("bad:name", "claude", None).is_err());
        assert!(ambient.new_window_args("bad.name", "claude", None).is_err());
        assert!(ambient.new_window_args("-flag", "claude", None).is_err());
        assert!(ambient.new_window_args("jeesh", "   ", None).is_err());
    }

    #[test]
    fn selects_session_dir_from_session_path_with_pane_fallback() {
        let pane = |session: &str, cwd: &str, activity: Option<u64>| PaneInfo {
            pane_id: "%1".to_string(),
            session_name: session.to_string(),
            window_index: 0,
            window_name: "zsh".to_string(),
            command: "zsh".to_string(),
            cwd: cwd.to_string(),
            title: String::new(),
            pid: 1,
            window_activity: activity,
            alternate_screen: false,
            agent: None,
        };

        let sessions = vec![
            SessionInfo {
                name: "jeesh".to_string(),
                path: "/home/ender/coding/jeesh".to_string(),
            },
            SessionInfo {
                name: "jeesh-api".to_string(),
                path: "/home/ender/coding/jeesh-api".to_string(),
            },
            SessionInfo {
                name: "stale".to_string(),
                path: "/deleted/dir".to_string(),
            },
            SessionInfo {
                name: "empty".to_string(),
                path: String::new(),
            },
        ];

        let panes = vec![
            pane("jeesh", "/tmp/other", Some(999)),
            pane("stale", "/home/ender/older", Some(100)),
            pane("stale", "/home/ender/newer", Some(200)),
            pane("stale", "/missing/pane", Some(300)),
            pane("empty", "/home/ender/first", None),
            pane("empty", "/home/ender/second", None),
        ];

        let is_dir = |p: &Path| {
            matches!(
                p.to_str(),
                Some(
                    "/home/ender/coding/jeesh"
                        | "/home/ender/coding/jeesh-api"
                        | "/tmp/other"
                        | "/home/ender/older"
                        | "/home/ender/newer"
                        | "/home/ender/first"
                        | "/home/ender/second"
                )
            )
        };

        // Prefers exact-matching valid #{session_path} over pane cwd.
        assert_eq!(
            select_session_dir("jeesh", &sessions, &panes, is_dir).as_deref(),
            Some("/home/ender/coding/jeesh")
        );
        assert_eq!(
            select_session_dir("jeesh-api", &sessions, &panes, is_dir).as_deref(),
            Some("/home/ender/coding/jeesh-api")
        );

        // Falls back to most recently active valid pane cwd when #{session_path} is missing.
        assert_eq!(
            select_session_dir("stale", &sessions, &panes, is_dir).as_deref(),
            Some("/home/ender/newer")
        );

        // Deterministic earliest pane tie-breaker when activity is equal/absent.
        assert_eq!(
            select_session_dir("empty", &sessions, &panes, is_dir).as_deref(),
            Some("/home/ender/first")
        );

        // Returns None gracefully when no valid directory exists for the session.
        assert_eq!(
            select_session_dir("unknown", &sessions, &panes, is_dir),
            None
        );
        assert_eq!(
            select_session_dir("stale", &sessions, &panes, |_| false),
            None
        );
    }

    #[test]
    fn parses_pane_activity_attached_and_background_states() {
        let s = FIELD_SEPARATOR;
        let focused = parse_pane_activity_line(&format!(
            "keyboard{s}4{s}1{s}1{s}1{s}/home/ender/coding/keyboard{s}✳ cmo"
        ))
        .unwrap();
        assert_eq!(focused.target(), "keyboard:4");
        assert!(focused.is_active_attached);
        assert_eq!(focused.cwd, "/home/ender/coding/keyboard");
        assert_eq!(focused.pane_title, "✳ cmo");

        let detached = parse_pane_activity_line(&format!(
            "keyboard{s}4{s}0{s}1{s}1{s}/home/ender/coding/keyboard{s}"
        ))
        .unwrap();
        assert!(!detached.is_active_attached);
        assert_eq!(detached.pane_title, "");

        let bg_window = parse_pane_activity_line(&format!(
            "keyboard{s}2{s}1{s}0{s}1{s}/srv/app{s}title::jeesh::with-sep"
        ))
        .unwrap();
        assert!(!bg_window.is_active_attached);
        assert_eq!(bg_window.pane_title, "title::jeesh::with-sep");

        let bg_pane = parse_pane_activity_line(&format!(
            "keyboard{s}4{s}1{s}1{s}0{s}/home/ender/coding/keyboard{s}agy"
        ))
        .unwrap();
        assert!(!bg_pane.is_active_attached);

        assert!(parse_pane_activity_line("malformed").is_err());
    }
}
