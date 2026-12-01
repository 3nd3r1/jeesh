//! Optional user configuration loaded from `~/.config/jeesh/config.toml`.
//!
//! Missing config files fall back silently to built-in defaults so `jeesh`
//! remains zero-config out of the box.

use std::fs;
use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// Optional environment variable overriding the default config file path.
pub const CONFIG_ENV: &str = "JEESH_CONFIG";

/// Default number of scrollback lines captured above the visible pane screen.
pub const DEFAULT_PREVIEW_LINES: usize = 500;

/// User preference for default TUI sidebar ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortPreference {
    #[default]
    Recent,
    Project,
}

impl SortPreference {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Recent => "recent",
            Self::Project => "project",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "recent" => Ok(Self::Recent),
            "project" => Ok(Self::Project),
            other => Err(Error::Parse(format!(
                "invalid sort value {other:?} (expected \"recent\" or \"project\")"
            ))),
        }
    }
}

/// Optional user settings loaded from `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub sort: SortPreference,
    pub preview_lines: usize,
    pub notify: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sort: SortPreference::default(),
            preview_lines: DEFAULT_PREVIEW_LINES,
            notify: false,
        }
    }
}

/// Resolve the default config path (`$JEESH_CONFIG`, `$XDG_CONFIG_HOME/jeesh/config.toml`,
/// or `$HOME/.config/jeesh/config.toml`).
#[must_use]
pub fn default_config_path() -> PathBuf {
    if let Ok(override_path) = std::env::var(CONFIG_ENV)
        && !override_path.trim().is_empty()
    {
        return PathBuf::from(override_path);
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("jeesh").join("config.toml");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(".config")
            .join("jeesh")
            .join("config.toml");
    }
    PathBuf::from(".config").join("jeesh").join("config.toml")
}

/// Load configuration from `path`, returning [`Config::default()`] when the file does not exist.
pub fn load_config_from(path: &Path) -> Result<Config> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(err) => return Err(err.into()),
    };
    parse_config(&contents).map_err(|err| Error::Parse(format!("{}: {err}", path.display())))
}

/// Load configuration from [`default_config_path`], returning defaults plus a warning string
/// on error so callers (especially `jeesh hook` and the TUI) never crash on a bad config file.
#[must_use]
pub fn load_config_or_default() -> (Config, Option<String>) {
    let path = default_config_path();
    match load_config_from(&path) {
        Ok(config) => (config, None),
        Err(err) => (Config::default(), Some(format!("config warning: {err}"))),
    }
}

/// Parse a `config.toml` string into [`Config`].
pub fn parse_config(input: &str) -> Result<Config> {
    let mut config = Config::default();

    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let section = line[1..line.len() - 1].trim();
            if matches!(section, "tui" | "general" | "jeesh") {
                continue;
            }
            return Err(Error::Parse(format!(
                "line {line_no}: unknown section [{section}]"
            )));
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(Error::Parse(format!(
                "line {line_no}: expected `key = value`, got {line:?}"
            )));
        };
        let key = key.trim();
        let value = value.trim();

        match key {
            "sort" => {
                let unquoted = unquote_string(value).ok_or_else(|| {
                    Error::Parse(format!(
                        "line {line_no}: `sort` must be a quoted string (\"recent\" or \"project\")"
                    ))
                })?;
                config.sort = SortPreference::parse(unquoted)
                    .map_err(|err| Error::Parse(format!("line {line_no}: {err}")))?;
            }
            "preview_lines" => {
                config.preview_lines = value.parse::<usize>().map_err(|_| {
                    Error::Parse(format!(
                        "line {line_no}: `preview_lines` must be a non-negative integer, got {value:?}"
                    ))
                })?;
            }
            "notify" => {
                config.notify = match value {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(Error::Parse(format!(
                            "line {line_no}: `notify` must be `true` or `false`, got {value:?}"
                        )));
                    }
                };
            }
            other => {
                return Err(Error::Parse(format!(
                    "line {line_no}: unknown config key {other:?}"
                )));
            }
        }
    }

    Ok(config)
}

fn strip_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn unquote_string(raw: &str) -> Option<&str> {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        Some(&raw[1..raw.len() - 1])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_config_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        std::env::temp_dir().join(format!(
            "jeesh-config-test-{label}-{}-{nanos}.toml",
            std::process::id()
        ))
    }

    #[test]
    fn missing_config_file_returns_defaults() {
        let path = temp_config_path("missing");
        let config = load_config_from(&path).unwrap();
        assert_eq!(config, Config::default());
        assert_eq!(config.sort, SortPreference::Recent);
        assert_eq!(config.preview_lines, DEFAULT_PREVIEW_LINES);
        assert!(!config.notify);
    }

    #[test]
    fn parses_full_and_partial_configs_with_comments_and_sections() {
        let full = r#"
# User preferences for jeesh
sort = "project" # inline comment
preview_lines = 1200
notify = true
"#;
        assert_eq!(
            parse_config(full).unwrap(),
            Config {
                sort: SortPreference::Project,
                preview_lines: 1200,
                notify: true,
            }
        );

        let partial = "[tui]\nsort = 'recent'\n";
        assert_eq!(
            parse_config(partial).unwrap(),
            Config {
                sort: SortPreference::Recent,
                preview_lines: DEFAULT_PREVIEW_LINES,
                notify: false,
            }
        );

        let path = temp_config_path("valid");
        fs::write(&path, "notify = true\npreview_lines = 250\n").unwrap();
        let loaded = load_config_from(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.sort, SortPreference::Recent);
        assert_eq!(loaded.preview_lines, 250);
        assert!(loaded.notify);
    }

    #[test]
    fn rejects_invalid_keys_values_and_syntax_with_line_numbers() {
        let err = parse_config("sort = project").unwrap_err().to_string();
        assert!(err.contains("line 1"));

        let err = parse_config("sort = \"bogus\"").unwrap_err().to_string();
        assert!(err.contains("line 1"));

        let err = parse_config("preview_lines = -5").unwrap_err().to_string();
        assert!(err.contains("line 1"));

        let err = parse_config("notify = yes").unwrap_err().to_string();
        assert!(err.contains("line 1"));

        let err = parse_config("\nunknown_key = 1").unwrap_err().to_string();
        assert!(err.contains("line 2"));

        let err = parse_config("not a key value").unwrap_err().to_string();
        assert!(err.contains("line 1"));
    }
}
