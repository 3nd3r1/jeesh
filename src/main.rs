mod cli;

use std::process::ExitCode;

use cli::{Command, help_text, parse_args};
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
        Command::Tui => Err(Error::unimplemented("interactive TUI", "m-3")),
        Command::Hook { .. } => Err(Error::unimplemented("`hook` command", "m-1")),
        Command::List { .. } => Err(Error::unimplemented("`list` command", "m-1")),
        Command::Capture { .. } => Err(Error::unimplemented("`capture` command", "m-2")),
        Command::Send { .. } => Err(Error::unimplemented("`send` command", "m-2")),
    }
}
