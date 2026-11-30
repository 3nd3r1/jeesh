//! Core engine library for `jeesh`.
//!
//! Keeps tmux discovery, state enrichment, preview capture, and pane actions
//! independent from the CLI and TUI frontends.

use std::fmt;

/// Crate package name.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// Crate package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Core error type shared across `jeesh` frontends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Placeholder for milestone features not yet implemented.
    Unimplemented {
        feature: &'static str,
        milestone: &'static str,
    },
}

impl Error {
    #[must_use]
    pub const fn unimplemented(feature: &'static str, milestone: &'static str) -> Self {
        Self::Unimplemented { feature, milestone }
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
        }
    }
}

impl std::error::Error for Error {}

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
