use std::fmt;

use jeesh::web::{DEFAULT_HOST, DEFAULT_PORT};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    Root,
    Init,
    Web,
    Hook,
    List,
    Capture,
    Send,
    Kill,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Tui,
    Init {
        dry_run: bool,
        notify: bool,
    },
    Web {
        host: String,
        port: u16,
    },
    Hook {
        event: String,
        agent: Option<String>,
        pane: Option<String>,
        notify: bool,
    },
    List {
        json: bool,
    },
    Capture {
        pane: String,
    },
    Send {
        pane: String,
        key: Option<String>,
        message: Option<String>,
    },
    Kill {
        pane: String,
    },
    Help(HelpTopic),
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub topic: HelpTopic,
}

impl ParseError {
    fn new(topic: HelpTopic, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            topic,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

pub fn parse_args<I, S>(args: I) -> Result<Command, ParseError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let args: Vec<String> = args.into_iter().map(Into::into).collect();
    let Some((first, rest)) = args.split_first() else {
        return Ok(Command::Tui);
    };

    match first.as_str() {
        "-h" | "--help" => Ok(Command::Help(HelpTopic::Root)),
        "-V" | "--version" => Ok(Command::Version),
        "help" => parse_help(rest),
        "init" => parse_init(rest),
        "web" => parse_web(rest),
        "hook" => parse_hook(rest),
        "list" => parse_list(rest),
        "capture" => parse_capture(rest),
        "send" => parse_send(rest),
        "kill" => parse_kill(rest),
        other => Err(ParseError::new(
            HelpTopic::Root,
            format!("unknown command or option: {other}"),
        )),
    }
}

fn parse_help(args: &[String]) -> Result<Command, ParseError> {
    match args {
        [] => Ok(Command::Help(HelpTopic::Root)),
        [sub] => match sub.as_str() {
            "init" => Ok(Command::Help(HelpTopic::Init)),
            "web" => Ok(Command::Help(HelpTopic::Web)),
            "hook" => Ok(Command::Help(HelpTopic::Hook)),
            "list" => Ok(Command::Help(HelpTopic::List)),
            "capture" => Ok(Command::Help(HelpTopic::Capture)),
            "send" => Ok(Command::Help(HelpTopic::Send)),
            "kill" => Ok(Command::Help(HelpTopic::Kill)),
            other => Err(ParseError::new(
                HelpTopic::Root,
                format!("unknown help topic: {other}"),
            )),
        },
        _ => Err(ParseError::new(
            HelpTopic::Root,
            "too many arguments for help",
        )),
    }
}

fn parse_init(args: &[String]) -> Result<Command, ParseError> {
    let mut dry_run = false;
    let mut notify = true;

    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::Init)),
            "--dry-run" => dry_run = true,
            "--no-notify" => notify = false,
            other => {
                return Err(ParseError::new(
                    HelpTopic::Init,
                    format!("unknown option for init: {other}"),
                ));
            }
        }
    }

    Ok(Command::Init { dry_run, notify })
}

fn parse_web(args: &[String]) -> Result<Command, ParseError> {
    let mut host = DEFAULT_HOST.to_string();
    let mut port = DEFAULT_PORT;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::Web)),
            "--host" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| ParseError::new(HelpTopic::Web, "missing value for --host"))?;
                if value.trim().is_empty() {
                    return Err(ParseError::new(HelpTopic::Web, "--host cannot be empty"));
                }
                host = value.clone();
            }
            "--port" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| ParseError::new(HelpTopic::Web, "missing value for --port"))?;
                port = value.parse::<u16>().map_err(|_| {
                    ParseError::new(HelpTopic::Web, format!("invalid port number: {value:?}"))
                })?;
            }
            other => {
                return Err(ParseError::new(
                    HelpTopic::Web,
                    format!("unknown option for web: {other}"),
                ));
            }
        }
        i += 1;
    }

    Ok(Command::Web { host, port })
}

fn parse_hook(args: &[String]) -> Result<Command, ParseError> {
    let mut event: Option<String> = None;
    let mut agent: Option<String> = None;
    let mut pane: Option<String> = None;
    let mut notify = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::Hook)),
            "--notify" => notify = true,
            "--agent" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| ParseError::new(HelpTopic::Hook, "missing value for --agent"))?;
                agent = Some(value.clone());
            }
            "--pane" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| ParseError::new(HelpTopic::Hook, "missing value for --pane"))?;
                pane = Some(value.clone());
            }
            flag if flag.starts_with('-') => {
                return Err(ParseError::new(
                    HelpTopic::Hook,
                    format!("unknown option for hook: {flag}"),
                ));
            }
            value => {
                if event.is_some() {
                    return Err(ParseError::new(
                        HelpTopic::Hook,
                        format!("unexpected extra argument for hook: {value}"),
                    ));
                }
                event = Some(value.to_string());
            }
        }
        i += 1;
    }

    let event = event
        .ok_or_else(|| ParseError::new(HelpTopic::Hook, "missing required <event> argument"))?;
    Ok(Command::Hook {
        event,
        agent,
        pane,
        notify,
    })
}

fn parse_list(args: &[String]) -> Result<Command, ParseError> {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::List)),
            "--json" => json = true,
            other => {
                return Err(ParseError::new(
                    HelpTopic::List,
                    format!("unknown argument for list: {other}"),
                ));
            }
        }
    }
    Ok(Command::List { json })
}

fn parse_capture(args: &[String]) -> Result<Command, ParseError> {
    let mut pane: Option<String> = None;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::Capture)),
            flag if flag.starts_with('-') => {
                return Err(ParseError::new(
                    HelpTopic::Capture,
                    format!("unknown option for capture: {flag}"),
                ));
            }
            value => {
                if pane.is_some() {
                    return Err(ParseError::new(
                        HelpTopic::Capture,
                        format!("unexpected extra argument for capture: {value}"),
                    ));
                }
                pane = Some(value.to_string());
            }
        }
    }

    let pane = pane
        .ok_or_else(|| ParseError::new(HelpTopic::Capture, "missing required <pane> argument"))?;
    Ok(Command::Capture { pane })
}

fn parse_send(args: &[String]) -> Result<Command, ParseError> {
    let mut pane: Option<String> = None;
    let mut key: Option<String> = None;
    let mut message_parts: Vec<String> = Vec::new();
    let mut raw_args = false;
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];
        if !raw_args {
            match arg.as_str() {
                "-h" | "--help" => return Ok(Command::Help(HelpTopic::Send)),
                "--" => {
                    raw_args = true;
                    i += 1;
                    continue;
                }
                "--key" => {
                    i += 1;
                    let value = args.get(i).ok_or_else(|| {
                        ParseError::new(HelpTopic::Send, "missing value for --key")
                    })?;
                    key = Some(value.clone());
                    i += 1;
                    continue;
                }
                flag if flag.starts_with('-') => {
                    return Err(ParseError::new(
                        HelpTopic::Send,
                        format!("unknown option for send: {flag}"),
                    ));
                }
                _ => {}
            }
        }

        if pane.is_none() {
            pane = Some(arg.clone());
        } else {
            message_parts.push(arg.clone());
        }
        i += 1;
    }

    let pane =
        pane.ok_or_else(|| ParseError::new(HelpTopic::Send, "missing required <pane> argument"))?;

    if key.is_some() && !message_parts.is_empty() {
        return Err(ParseError::new(
            HelpTopic::Send,
            "cannot combine --key with prompt message arguments",
        ));
    }

    let message = if message_parts.is_empty() {
        None
    } else {
        Some(message_parts.join(" "))
    };

    Ok(Command::Send { pane, key, message })
}

fn parse_kill(args: &[String]) -> Result<Command, ParseError> {
    let mut pane: Option<String> = None;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help(HelpTopic::Kill)),
            flag if flag.starts_with('-') => {
                return Err(ParseError::new(
                    HelpTopic::Kill,
                    format!("unknown option for kill: {flag}"),
                ));
            }
            value => {
                if pane.is_some() {
                    return Err(ParseError::new(
                        HelpTopic::Kill,
                        format!("unexpected extra argument for kill: {value}"),
                    ));
                }
                pane = Some(value.to_string());
            }
        }
    }

    let pane =
        pane.ok_or_else(|| ParseError::new(HelpTopic::Kill, "missing required <pane> argument"))?;
    Ok(Command::Kill { pane })
}

pub fn help_text(topic: HelpTopic) -> &'static str {
    match topic {
        HelpTopic::Root => {
            "\
jeesh - tmux-native console for Claude Code and Antigravity CLI

Usage:
  jeesh [COMMAND]

Commands:
  init              Configure Claude Code and agy hooks and print tmux binding
  web               Start the local browser dashboard and HTTP/SSE API
  hook <event>      Record an agent lifecycle hook event
  list              List discovered live agent panes
  capture <pane>    Capture live ANSI output from a target pane
  send <pane>       Send a prompt or key to a target pane
  kill <pane>       Close a target agent pane and clean up its state
  help [command]    Show help for jeesh or a subcommand

Options:
  -h, --help        Print help
  -V, --version     Print version

Running `jeesh` with no command launches the interactive TUI."
        }

        HelpTopic::Init => {
            "\
Configure Claude Code and agy hooks automatically

Usage:
  jeesh init [--dry-run] [--no-notify]

Options:
  --dry-run         Preview hook config changes without writing files
  --no-notify       Omit --notify from Stop and Notification hook commands
  -h, --help        Print help"
        }

        HelpTopic::Web => {
            "\
Start the local browser dashboard and HTTP/SSE API

Usage:
  jeesh web [--host <addr>] [--port <port>]

Options:
  --host <addr>     Bind address (default: 127.0.0.1)
  --port <port>     Bind port (default: 7777)
  -h, --help        Print help"
        }

        HelpTopic::Hook => {
            "\
Record an agent lifecycle hook event

Usage:
  jeesh hook <event> [--agent <name>] [--pane <pane_id>] [--notify]

Options:
  --agent <name>    Agent name (e.g. claude, agy)
  --pane <pane_id>  Override $TMUX_PANE target pane ID
  --notify          Send a desktop notification via notify-send on background waiting/idle transitions (or set JEESH_NOTIFY=1)
  -h, --help        Print help"
        }

        HelpTopic::List => {
            "\
List discovered live agent panes

Usage:
  jeesh list [--json]

Options:
  --json            Emit machine-readable JSON
  -h, --help        Print help"
        }

        HelpTopic::Capture => {
            "\
Capture live ANSI output from a target pane

Usage:
  jeesh capture <pane>

Options:
  -h, --help        Print help"
        }

        HelpTopic::Send => {
            "\
Send a prompt or control key to a target pane

Usage:
  jeesh send <pane> [--key <key> | <message>...]

Options:
  --key <key>       Send a tmux key or alias (accept, reject, interrupt, Enter, Escape, C-c, Up, Down)
  -h, --help        Print help

When neither --key nor <message> is given, prompt text is read from stdin."
        }

        HelpTopic::Kill => {
            "\
Close a target tmux pane and remove its hook state

Usage:
  jeesh kill <pane>

Options:
  -h, --help        Print help"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_defaults_to_tui() {
        let cmd = parse_args::<_, &str>([]).unwrap();
        assert_eq!(cmd, Command::Tui);
    }

    #[test]
    fn parses_help_and_version_flags() {
        assert_eq!(
            parse_args(["--help"]).unwrap(),
            Command::Help(HelpTopic::Root)
        );
        assert_eq!(parse_args(["-h"]).unwrap(), Command::Help(HelpTopic::Root));
        assert_eq!(
            parse_args(["help", "send"]).unwrap(),
            Command::Help(HelpTopic::Send)
        );
        assert_eq!(parse_args(["--version"]).unwrap(), Command::Version);
        assert_eq!(parse_args(["-V"]).unwrap(), Command::Version);
    }

    #[test]
    fn parses_hook_subcommand() {
        let cmd = parse_args([
            "hook", "Stop", "--agent", "claude", "--pane", "%10", "--notify",
        ])
        .unwrap();
        assert_eq!(
            cmd,
            Command::Hook {
                event: "Stop".to_string(),
                agent: Some("claude".to_string()),
                pane: Some("%10".to_string()),
                notify: true,
            }
        );
    }

    #[test]
    fn hook_requires_event() {
        let err = parse_args(["hook"]).unwrap_err();
        assert_eq!(err.topic, HelpTopic::Hook);
        assert!(err.message.contains("<event>"));
    }

    #[test]
    fn parses_list_subcommand() {
        assert_eq!(parse_args(["list"]).unwrap(), Command::List { json: false });
        assert_eq!(
            parse_args(["list", "--json"]).unwrap(),
            Command::List { json: true }
        );
    }

    #[test]
    fn parses_capture_subcommand() {
        assert_eq!(
            parse_args(["capture", "%42"]).unwrap(),
            Command::Capture {
                pane: "%42".to_string()
            }
        );
    }

    #[test]
    fn parses_kill_subcommand() {
        assert_eq!(
            parse_args(["kill", "%42"]).unwrap(),
            Command::Kill {
                pane: "%42".to_string()
            }
        );
        assert_eq!(
            parse_args(["kill", "--help"]).unwrap(),
            Command::Help(HelpTopic::Kill)
        );
        assert_eq!(
            parse_args(["help", "kill"]).unwrap(),
            Command::Help(HelpTopic::Kill)
        );
        assert_eq!(parse_args(["kill"]).unwrap_err().topic, HelpTopic::Kill);
        assert_eq!(
            parse_args(["kill", "%1", "%2"]).unwrap_err().topic,
            HelpTopic::Kill
        );
        assert_eq!(
            parse_args(["kill", "--bogus"]).unwrap_err().topic,
            HelpTopic::Kill
        );
    }

    #[test]
    fn parses_send_subcommand_variants() {
        assert_eq!(
            parse_args(["send", "%10", "hello", "world"]).unwrap(),
            Command::Send {
                pane: "%10".to_string(),
                key: None,
                message: Some("hello world".to_string()),
            }
        );
        assert_eq!(
            parse_args(["send", "%10", "--key", "Enter"]).unwrap(),
            Command::Send {
                pane: "%10".to_string(),
                key: Some("Enter".to_string()),
                message: None,
            }
        );
        assert_eq!(
            parse_args(["send", "%10", "--", "--flag-like-text"]).unwrap(),
            Command::Send {
                pane: "%10".to_string(),
                key: None,
                message: Some("--flag-like-text".to_string()),
            }
        );
    }

    #[test]
    fn send_rejects_key_and_message_together() {
        let err = parse_args(["send", "%10", "--key", "Enter", "hi"]).unwrap_err();
        assert_eq!(err.topic, HelpTopic::Send);
    }

    #[test]
    fn parses_init_subcommand() {
        assert_eq!(
            parse_args(["init"]).unwrap(),
            Command::Init {
                dry_run: false,
                notify: true,
            }
        );
        assert_eq!(
            parse_args(["init", "--dry-run", "--no-notify"]).unwrap(),
            Command::Init {
                dry_run: true,
                notify: false,
            }
        );
        assert_eq!(
            parse_args(["init", "--help"]).unwrap(),
            Command::Help(HelpTopic::Init)
        );
        let err = parse_args(["init", "--bogus"]).unwrap_err();
        assert_eq!(err.topic, HelpTopic::Init);
    }

    #[test]
    fn parses_web_subcommand() {
        assert_eq!(
            parse_args(["web"]).unwrap(),
            Command::Web {
                host: DEFAULT_HOST.to_string(),
                port: DEFAULT_PORT,
            }
        );
        assert_eq!(
            parse_args(["web", "--host", "0.0.0.0", "--port", "8080"]).unwrap(),
            Command::Web {
                host: "0.0.0.0".to_string(),
                port: 8080,
            }
        );
        assert_eq!(
            parse_args(["web", "--help"]).unwrap(),
            Command::Help(HelpTopic::Web)
        );
        assert_eq!(
            parse_args(["web", "--port", "not-a-port"])
                .unwrap_err()
                .topic,
            HelpTopic::Web
        );
    }

    #[test]
    fn rejects_unknown_command() {
        let err = parse_args(["bogus"]).unwrap_err();
        assert_eq!(err.topic, HelpTopic::Root);
    }
}
