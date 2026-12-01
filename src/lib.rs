//! Core engine library for `jeesh`.
//!
//! Keeps tmux discovery, state enrichment, preview capture, and pane actions
//! independent from the CLI and TUI frontends.

pub mod agent;
pub mod claude;
pub mod config;
pub mod discovery;
pub mod hook;
pub mod init;
pub mod notify;
pub mod state;
pub mod tmux;
pub mod transcript;
pub mod web;

use std::fmt;

/// Crate package name.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// Crate package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Core result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Core error type shared across `jeesh` frontends.
#[derive(Debug)]
pub enum Error {
    /// Placeholder for milestone features not yet implemented.
    Unimplemented {
        feature: &'static str,
        milestone: &'static str,
    },
    /// Underlying filesystem or process I/O error.
    Io(std::io::Error),
    /// Non-zero exit from a tmux command.
    Tmux(String),
    /// Failed to parse tmux output or metadata.
    Parse(String),
}

impl Error {
    #[must_use]
    pub const fn unimplemented(feature: &'static str, milestone: &'static str) -> Self {
        Self::Unimplemented { feature, milestone }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unimplemented { feature, milestone } => {
                write!(
                    f,
                    "{feature} is not implemented yet (planned for {milestone})"
                )
            }
            Self::Io(err) => write!(f, "i/o error: {err}"),
            Self::Tmux(msg) => write!(f, "tmux error: {msg}"),
            Self::Parse(msg) => write!(f, "parse error: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Unimplemented { .. } | Self::Tmux(_) | Self::Parse(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_error_formats_feature_and_milestone() {
        let err = Error::unimplemented("pane discovery", "m-1");
        assert_eq!(
            err.to_string(),
            "pane discovery is not implemented yet (planned for m-1)"
        );
    }
}
