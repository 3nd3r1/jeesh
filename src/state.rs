//! Hook runtime state storage (`$XDG_RUNTIME_DIR/jeesh/<pane_id>.json`) and stale pruning.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::agent::AgentKind;
use crate::{Error, Result};

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Normalized lifecycle status of an agent pane.
///
/// Variant declaration order matches display priority: `Waiting` surfaces first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentStatus {
    Waiting,
    Working,
    Idle,
    Unknown,
}

impl AgentStatus {
    /// Canonical lowercase label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Working => "working",
            Self::Idle => "idle",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for AgentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Persisted hook state for a single tmux pane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookState {
    pub pane: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentKind>,
    pub status: AgentStatus,
    /// Unix timestamp in seconds when this hook state was recorded.
    pub updated_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_prompt: Option<String>,
}

/// Return current Unix epoch time in seconds.
#[must_use]
pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Validate a tmux pane ID (`%` followed by one or more ASCII digits).
///
/// Prevents path traversal when constructing `<state_dir>/<pane_id>.json`.
pub fn validate_pane_id(pane_id: &str) -> Result<()> {
    let valid = pane_id
        .strip_prefix('%')
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()));
    if valid {
        Ok(())
    } else {
        Err(Error::Parse(format!("invalid tmux pane id: {pane_id:?}")))
    }
}

/// Default runtime directory: `$XDG_RUNTIME_DIR/jeesh` (falling back to `$TMPDIR/jeesh-runtime`).
#[must_use]
pub fn default_state_dir() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR")
        && !runtime_dir.trim().is_empty()
    {
        return PathBuf::from(runtime_dir).join("jeesh");
    }
    std::env::temp_dir().join("jeesh-runtime")
}

/// Persistent directory-backed store for per-pane hook state files.
#[derive(Debug, Clone)]
pub struct StateStore {
    dir: PathBuf,
}

impl StateStore {
    /// Open a store backed by `dir`.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Open the default runtime store under `$XDG_RUNTIME_DIR/jeesh`.
    #[must_use]
    pub fn default_runtime() -> Self {
        Self::new(default_state_dir())
    }

    /// Underlying directory path.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Return the state file path for a validated pane ID.
    pub fn path_for_pane(&self, pane_id: &str) -> Result<PathBuf> {
        validate_pane_id(pane_id)?;
        Ok(self.dir.join(format!("{pane_id}.json")))
    }

    /// Atomically write hook state to `<dir>/<pane_id>.json`.
    pub fn write(&self, state: &HookState) -> Result<PathBuf> {
        let target = self.path_for_pane(&state.pane)?;
        fs::create_dir_all(&self.dir)?;

        let payload = serde_json::to_vec_pretty(state)
            .map_err(|err| Error::Parse(format!("failed to serialize hook state: {err}")))?;

        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_path = self.dir.join(format!(
            ".{}.{}.{}.tmp",
            state.pane,
            std::process::id(),
            seq
        ));

        fs::write(&tmp_path, payload)?;
        if let Err(err) = fs::rename(&tmp_path, &target) {
            let _ = fs::remove_file(&tmp_path);
            return Err(Error::Io(err));
        }

        Ok(target)
    }

    /// Read hook state for a single pane ID, returning `Ok(None)` if absent.
    pub fn read(&self, pane_id: &str) -> Result<Option<HookState>> {
        let path = self.path_for_pane(pane_id)?;
        match fs::read_to_string(&path) {
            Ok(raw) => {
                let state = serde_json::from_str(&raw).map_err(|err| {
                    Error::Parse(format!(
                        "invalid hook state json in {}: {err}",
                        path.display()
                    ))
                })?;
                Ok(Some(state))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(Error::Io(err)),
        }
    }

    /// Read all valid `<pane_id>.json` state files, skipping malformed entries or a missing dir.
    pub fn read_all(&self) -> Result<HashMap<String, HookState>> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
            Err(err) => return Err(Error::Io(err)),
        };

        let mut states = HashMap::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(pane_id) = pane_id_from_filename(&path) else {
                continue;
            };
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            if let Ok(state) = serde_json::from_str::<HookState>(&raw) {
                states.insert(pane_id.to_string(), state);
            }
        }

        Ok(states)
    }

    /// Remove the hook state file for `pane_id`, returning `true` if a file was removed.
    pub fn remove(&self, pane_id: &str) -> Result<bool> {
        let path = self.path_for_pane(pane_id)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(Error::Io(err)),
        }
    }

    /// Remove `<pane_id>.json` files whose pane ID is not in `live_panes`.
    ///
    /// Leaves active pane files and unrelated files in the directory untouched.
    /// Returns the sorted list of pruned pane IDs.
    pub fn prune_stale(&self, live_panes: &HashSet<String>) -> Result<Vec<String>> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(Error::Io(err)),
        };

        let mut pruned = Vec::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(pane_id) = pane_id_from_filename(&path) else {
                continue;
            };
            if !live_panes.contains(pane_id) {
                match fs::remove_file(&path) {
                    Ok(()) => pruned.push(pane_id.to_string()),
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                    Err(err) => return Err(Error::Io(err)),
                }
            }
        }

        pruned.sort();
        Ok(pruned)
    }
}

fn pane_id_from_filename(path: &Path) -> Option<&str> {
    let name = path.file_name()?.to_str()?;
    let pane_id = name.strip_suffix(".json")?;
    validate_pane_id(pane_id).ok()?;
    Some(pane_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(label: &str) -> StateStore {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "jeesh-state-test-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        StateStore::new(dir)
    }

    #[test]
    fn validates_pane_ids_and_rejects_traversal() {
        assert!(validate_pane_id("%0").is_ok());
        assert!(validate_pane_id("%42").is_ok());

        assert!(validate_pane_id("").is_err());
        assert!(validate_pane_id("%").is_err());
        assert!(validate_pane_id("42").is_err());
        assert!(validate_pane_id("%10/../etc").is_err());
        assert!(validate_pane_id("../%10").is_err());
        assert!(validate_pane_id("%abc").is_err());
    }

    #[test]
    fn atomically_writes_and_reads_hook_state() {
        let store = temp_store("rw");
        let state = HookState {
            pane: "%10".to_string(),
            agent: Some(AgentKind::Claude),
            status: AgentStatus::Waiting,
            updated_at: 1_796_028_700,
            message: Some("Approve bash command?".to_string()),
            conversation_id: Some("conv-10".to_string()),
            first_prompt: Some("Fix the failing test".to_string()),
        };

        let path = store.write(&state).unwrap();
        assert_eq!(path, store.dir().join("%10.json"));
        assert_eq!(store.read("%10").unwrap(), Some(state.clone()));
        assert_eq!(store.read("%99").unwrap(), None);

        // Overwrite with updated status atomically.
        let updated = HookState {
            status: AgentStatus::Idle,
            message: None,
            ..state
        };
        store.write(&updated).unwrap();
        assert_eq!(store.read("%10").unwrap(), Some(updated));

        // No leftover temp files.
        let entries: Vec<_> = fs::read_dir(store.dir())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["%10.json"]);

        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn prunes_stale_panes_and_ignores_unrelated_files() {
        let store = temp_store("prune");
        for pane in ["%1", "%2", "%3"] {
            store
                .write(&HookState {
                    pane: pane.to_string(),
                    agent: Some(AgentKind::Agy),
                    status: AgentStatus::Working,
                    updated_at: 100,
                    message: None,
                    conversation_id: None,
                    first_prompt: None,
                })
                .unwrap();
        }
        let unrelated = store.dir().join("notes.json");
        fs::write(&unrelated, "{}").unwrap();
        let other = store.dir().join("README.txt");
        fs::write(&other, "keep").unwrap();

        let live = HashSet::from(["%2".to_string()]);
        let pruned = store.prune_stale(&live).unwrap();
        assert_eq!(pruned, vec!["%1", "%3"]);

        assert!(!store.dir().join("%1.json").exists());
        assert!(store.dir().join("%2.json").exists());
        assert!(!store.dir().join("%3.json").exists());
        assert!(unrelated.exists());
        assert!(other.exists());

        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn read_all_and_prune_handle_missing_dir() {
        let store = temp_store("missing");
        assert!(store.read_all().unwrap().is_empty());
        assert!(store.prune_stale(&HashSet::new()).unwrap().is_empty());
        assert!(!store.remove("%1").unwrap());
    }

    #[test]
    fn removes_single_pane_state_and_validates_id() {
        let store = temp_store("remove");
        store
            .write(&HookState {
                pane: "%42".to_string(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Idle,
                updated_at: 100,
                message: None,
                conversation_id: None,
                first_prompt: None,
            })
            .unwrap();

        assert!(store.remove("%42").unwrap());
        assert!(!store.remove("%42").unwrap());
        assert_eq!(store.read("%42").unwrap(), None);
        assert!(store.remove("bad-pane").is_err());

        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn deserializes_legacy_hook_state_without_conversation_or_prompt() {
        let legacy = r#"{
            "pane": "%10",
            "agent": "agy",
            "status": "idle",
            "updated_at": 1700000000
        }"#;
        let state: HookState = serde_json::from_str(legacy).unwrap();
        assert_eq!(state.pane, "%10");
        assert_eq!(state.conversation_id, None);
        assert_eq!(state.first_prompt, None);
    }
}
