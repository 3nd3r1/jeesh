//! Tmux client wrapper and pane discovery parser.
//!
//! `jeesh` stays a guest in the existing tmux server: it only queries panes via
//! `tmux list-panes -a` and never mutates global tmux options or hooks.

use std::path::PathBuf;
use std::process::Command;

use crate::agent::{AgentKind, PaneInfo};
use crate::state::validate_pane_id;
use crate::{Error, Result};

/// Printable ASCII separator survives `LC_ALL=C` (where tmux replaces control chars
/// including `\t` and `\x1f` with `_`) and avoids collisions with `|` or spaces.
pub const FIELD_SEPARATOR: &str = "::jeesh::";

/// Format string passed to `tmux list-panes -a -F`.
///
/// `#{pane_title}` is placed last so `splitn(8, FIELD_SEPARATOR)` preserves arbitrary
/// pane titles verbatim.
pub const LIST_PANES_FORMAT: &str = concat!(
    "#{pane_id}::jeesh::",
    "#{session_name}::jeesh::",
    "#{window_index}::jeesh::",
    "#{window_name}::jeesh::",
    "#{pane_current_command}::jeesh::",
    "#{pane_pid}::jeesh::",
    "#{pane_current_path}::jeesh::",
    "#{pane_title}",
);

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
        validate_pane_id(pane_id)?;
        let mut args = self.socket_prefix();
        args.extend([
            "capture-pane".to_string(),
            "-ep".to_string(),
            "-t".to_string(),
            pane_id.to_string(),
        ]);
        Ok(args)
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
        let args = self.capture_pane_args(pane_id)?;
        let output = self.command(&args).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Tmux(stderr.trim().to_string()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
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
    let fields: Vec<&str> = line.splitn(8, FIELD_SEPARATOR).collect();
    if fields.len() != 8 {
        return Err(Error::Parse(format!(
            "expected 8 fields in tmux pane row, got {}: {line:?}",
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
    let title = fields[7].to_string();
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
        agent,
    })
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

        assert!(ambient.capture_pane_args("not-a-pane").is_err());
        assert!(ambient.capture_pane_args("").is_err());
    }

    #[test]
    fn parses_panes_with_pipes_spaces_tabs_and_empty_titles() {
        let raw = format!(
            "%12{s}keyboard{s}4{s}zsh{s}claude{s}7636{s}/home/ender/my project{s}✳ fix | pipe\t& spaces\n\
             %7{s}jeesh{s}4{s}work{s}agy{s}6770{s}/home/ender/coding/jeesh{s}\n\
             %0{s}dotfiles{s}1{s}zsh{s}zsh{s}6559{s}/home/ender/dotfiles{s}~/dotfiles\n",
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
        assert_eq!(panes[0].title, "✳ fix | pipe\t& spaces");
        assert_eq!(panes[0].pid, 7636);
        assert_eq!(panes[0].agent, Some(AgentKind::Claude));

        assert_eq!(panes[1].pane_id, "%7");
        assert_eq!(panes[1].title, "");
        assert_eq!(panes[1].agent, Some(AgentKind::Agy));

        assert_eq!(panes[2].pane_id, "%0");
        assert_eq!(panes[2].agent, None);
    }

    #[test]
    fn rejects_malformed_pane_lines() {
        assert!(parse_pane_line("too|few|fields").is_err());

        let bad_pid = format!(
            "%1{s}main{s}0{s}w{s}agy{s}not-a-pid{s}/tmp{s}t",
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
}
