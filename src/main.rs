mod cli;

use std::io::{IsTerminal, Read};
use std::process::ExitCode;

use cli::{Command, help_text, parse_args};
use jeesh::hook::{PASSIVE_HOOK_RESPONSE, build_hook_state};
use jeesh::state::StateStore;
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
        Command::Hook { event, agent, pane } => run_hook(&event, agent.as_deref(), pane.as_deref()),
        Command::Tui => Err(Error::unimplemented("interactive TUI", "m-3")),
        Command::List { .. } => Err(Error::unimplemented("`list` command", "m-1")),
        Command::Capture { .. } => Err(Error::unimplemented("`capture` command", "m-2")),
        Command::Send { .. } => Err(Error::unimplemented("`send` command", "m-2")),
    }
}

fn run_hook(event: &str, agent: Option<&str>, pane: Option<&str>) -> Result<(), Error> {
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
    let state = build_hook_state(event, &pane_id, agent, stdin_json.as_deref())?;
    StateStore::default_runtime().write(&state)?;

    println!("{PASSIVE_HOOK_RESPONSE}");
    Ok(())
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
