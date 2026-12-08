mod cli;
mod tui;

use std::io::{IsTerminal, Read};
use std::process::ExitCode;

use cli::{Command, help_text, parse_args};
use jeesh::config::load_config_or_default;
use jeesh::discovery::{AgentInstance, discover_default_agents};
use jeesh::hook::{PASSIVE_HOOK_RESPONSE, build_hook_state, merge_with_previous};
use jeesh::init::{InitOptions, default_home_dir, format_init_report, run_init_in_home};
use jeesh::notify::{
    NOTIFY_ENV, build_notification, dispatch_notify_send, is_suppressed_by_focus,
    notify_enabled_with_default, resolve_notification_title, should_notify_transition,
};
use jeesh::state::StateStore;
use jeesh::tmux::TmuxClient;
use jeesh::web::run_web;
use jeesh::{Error, NAME, VERSION};

fn main() -> ExitCode {
    let command = match parse_args(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(err) => {
            eprintln!("error: {err}\n\n{}", help_text(err.topic));
            return ExitCode::from(2);
        }
    };

    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{NAME}: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), Error> {
    match command {
        Command::Help(topic) => {
            println!("{}", help_text(topic));
            Ok(())
        }
        Command::Version => {
            println!("{NAME} {VERSION}");
            Ok(())
        }
        Command::Init { dry_run, notify } => run_init(dry_run, notify),
        Command::Web { host, port } => run_web(&host, port),
        Command::Hook {
            event,
            agent,
            pane,
            notify,
        } => run_hook(&event, agent.as_deref(), pane.as_deref(), notify),
        Command::List { json } => run_list(json),
        Command::Capture { pane } => run_capture(&pane),
        Command::Send { pane, key, message } => run_send(&pane, key.as_deref(), message.as_deref()),
        Command::Kill { pane } => run_kill(&pane),
        Command::Tui => tui::run_tui(),
    }
}

fn run_init(dry_run: bool, notify: bool) -> Result<(), Error> {
    let home = default_home_dir()?;
    let results = run_init_in_home(&home, InitOptions { dry_run, notify })?;
    print!("{}", format_init_report(&results, dry_run));
    Ok(())
}

fn run_capture(pane: &str) -> Result<(), Error> {
    let output = TmuxClient::ambient().capture_pane(pane)?;
    print!("{output}");
    Ok(())
}

fn run_kill(pane: &str) -> Result<(), Error> {
    TmuxClient::ambient().kill_pane(pane)?;
    StateStore::default_runtime().remove(pane)?;
    Ok(())
}

fn run_send(pane: &str, key: Option<&str>, message: Option<&str>) -> Result<(), Error> {
    let tmux = TmuxClient::ambient();
    if let Some(key) = key {
        return tmux.send_key(pane, key);
    }

    let prompt = match message {
        Some(text) => text.to_string(),
        None => read_prompt_from_stdin()?,
    };
    tmux.send_prompt(pane, &prompt)
}

fn read_prompt_from_stdin() -> Result<String, Error> {
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err(Error::Parse(
            "missing prompt message (pass <message>, --key <key>, or pipe text on stdin)"
                .to_string(),
        ));
    }
    let mut buf = String::new();
    stdin.read_to_string(&mut buf)?;
    let prompt = strip_single_trailing_newline(&buf);
    if prompt.is_empty() {
        return Err(Error::Parse("stdin prompt cannot be empty".to_string()));
    }
    Ok(prompt.to_string())
}

fn strip_single_trailing_newline(input: &str) -> &str {
    input
        .strip_suffix("\r\n")
        .or_else(|| input.strip_suffix('\n'))
        .unwrap_or(input)
}

fn run_hook(
    event: &str,
    agent: Option<&str>,
    pane: Option<&str>,
    notify_flag: bool,
) -> Result<(), Error> {
    let resolved_pane = pane
        .map(ToOwned::to_owned)
        .or_else(|| std::env::var("TMUX_PANE").ok())
        .filter(|value| !value.trim().is_empty());

    let Some(pane_id) = resolved_pane else {
        // Running outside tmux without an explicit `--pane` is a safe no-op so
        // hooks configured globally never fail non-tmux agent sessions.
        println!("{PASSIVE_HOOK_RESPONSE}");
        return Ok(());
    };

    let stdin_json = read_optional_stdin()?;
    let store = StateStore::default_runtime();
    let prev = store.read(&pane_id).ok().flatten();
    let prev_status = prev.as_ref().map(|s| s.status);
    let state = merge_with_previous(
        build_hook_state(event, &pane_id, agent, stdin_json.as_deref())?,
        prev.as_ref(),
    );
    store.write(&state)?;

    let (config, config_warning) = load_config_or_default();
    if let Some(warning) = config_warning {
        eprintln!("jeesh: {warning}");
    }

    let env_notify = std::env::var(NOTIFY_ENV).ok();
    if notify_enabled_with_default(notify_flag, env_notify.as_deref(), config.notify)
        && should_notify_transition(prev_status, state.status)
    {
        let activity = TmuxClient::ambient().pane_activity(&pane_id).ok();
        if !is_suppressed_by_focus(activity.as_ref()) {
            let title = resolve_notification_title(&state, activity.as_ref());
            let notification = build_notification(&state, activity.as_ref(), title.as_deref());
            dispatch_notify_send(&notification);
        }
    }

    println!("{PASSIVE_HOOK_RESPONSE}");
    Ok(())
}

fn run_list(json: bool) -> Result<(), Error> {
    let agents = discover_default_agents()?;
    if json {
        let out = serde_json::to_string_pretty(&agents)
            .map_err(|err| Error::Parse(format!("failed to serialize agents: {err}")))?;
        println!("{out}");
        return Ok(());
    }

    println!("{}", format_agent_table(&agents));
    Ok(())
}

fn format_agent_table(agents: &[AgentInstance]) -> String {
    if agents.is_empty() {
        return "No live agent panes found.".to_string();
    }

    let rows: Vec<[String; 6]> = agents
        .iter()
        .map(|a| {
            let target = format!("{}:{}", a.tmux_session, a.window_index);
            let name = a.display_name().to_string();
            let message = a.message.clone().unwrap_or_default();
            [
                a.status.as_str().to_string(),
                a.agent.as_str().to_string(),
                a.pane_id.clone(),
                target,
                name,
                message,
            ]
        })
        .collect();

    let headers = ["STATUS", "AGENT", "PANE", "TARGET", "NAME", "MESSAGE"];
    let mut widths = [0usize; 6];
    for (col, header) in headers.iter().enumerate() {
        widths[col] = header.len();
    }
    for row in &rows {
        for (col, cell) in row.iter().enumerate() {
            widths[col] = widths[col].max(cell.chars().count());
        }
    }

    let show_message = rows.iter().any(|row| !row[5].is_empty());
    let col_count = if show_message { 6 } else { 5 };

    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(format_row(&headers[..col_count], &widths[..col_count]));
    for row in &rows {
        let refs: Vec<&str> = row[..col_count].iter().map(String::as_str).collect();
        lines.push(format_row(&refs, &widths[..col_count]));
    }
    lines.join("\n")
}

fn format_row(cells: &[&str], widths: &[usize]) -> String {
    let mut out = String::new();
    for (idx, (cell, width)) in cells.iter().zip(widths.iter()).enumerate() {
        if idx > 0 {
            out.push_str("  ");
        }
        out.push_str(cell);
        if idx + 1 < cells.len() {
            let pad = width.saturating_sub(cell.chars().count());
            for _ in 0..pad {
                out.push(' ');
            }
        }
    }
    out
}

fn read_optional_stdin() -> Result<Option<String>, Error> {
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Ok(None);
    }
    let mut buf = String::new();
    stdin.read_to_string(&mut buf)?;
    if buf.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(buf))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jeesh::agent::AgentKind;
    use jeesh::state::AgentStatus;

    #[test]
    fn formats_empty_and_populated_agent_tables() {
        assert_eq!(format_agent_table(&[]), "No live agent panes found.");

        let agents = vec![
            AgentInstance {
                pane_id: "%37".to_string(),
                agent: AgentKind::Claude,
                status: AgentStatus::Waiting,
                tmux_session: "keyboard".to_string(),
                window_index: 4,
                window_name: "zsh".to_string(),
                command: "claude".to_string(),
                cwd: "/home/ender/coding/keyboard".to_string(),
                project: "keyboard".to_string(),
                title: "✳ cmo".to_string(),
                display_title: "cmo".to_string(),
                pid: 160660,
                session_id: Some("sess-1".to_string()),
                session_name: Some("keyboard-6c".to_string()),
                started_at: Some(123),
                agent_role: Some("cmo".to_string()),
                status_updated_at: Some(456),
                window_activity: None,
                alternate_screen: false,
                message: Some("Approve bash?".to_string()),
            },
            AgentInstance {
                pane_id: "%7".to_string(),
                agent: AgentKind::Agy,
                status: AgentStatus::Idle,
                tmux_session: "jeesh".to_string(),
                window_index: 4,
                window_name: "zsh".to_string(),
                command: "agy".to_string(),
                cwd: "/home/ender/coding/jeesh".to_string(),
                project: "jeesh".to_string(),
                title: "agy".to_string(),
                display_title: "jeesh".to_string(),
                pid: 6770,
                session_id: None,
                session_name: None,
                started_at: None,
                agent_role: None,
                status_updated_at: Some(400),
                window_activity: None,
                alternate_screen: false,
                message: None,
            },
        ];

        let table = format_agent_table(&agents);
        assert!(table.contains("STATUS"));
        assert!(table.contains("MESSAGE"));
        assert!(table.contains("waiting  claude  %37"));
        assert!(table.contains("keyboard:4"));
        assert!(table.contains("cmo"));
        assert!(table.contains("Approve bash?"));
        assert!(table.contains("idle     agy     %7"));
    }

    #[test]
    fn strips_at_most_one_trailing_newline() {
        assert_eq!(strip_single_trailing_newline("hello\n"), "hello");
        assert_eq!(strip_single_trailing_newline("hello\r\n"), "hello");
        assert_eq!(strip_single_trailing_newline("a\nb\n"), "a\nb");
        assert_eq!(strip_single_trailing_newline("a\n\n"), "a\n");
        assert_eq!(strip_single_trailing_newline("no newline"), "no newline");
    }
}
