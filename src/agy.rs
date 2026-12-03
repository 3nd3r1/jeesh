//! Read-only lookup of Antigravity CLI (`agy`) conversation titles from
//! `~/.gemini/antigravity-cli/conversation_summaries.db`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

/// Default path to the `agy` conversation summaries SQLite database.
#[must_use]
pub fn default_summaries_db_path() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
    home.join(".gemini")
        .join("antigravity-cli")
        .join("conversation_summaries.db")
}

/// Look up non-empty conversation titles for the given `conversation_ids` in read-only mode.
///
/// Degrades gracefully to an empty (or partial) map when the database is missing,
/// locked, corrupt, or has an unexpected schema.
#[must_use]
pub fn load_conversation_titles<'a>(
    db_path: &Path,
    conversation_ids: impl IntoIterator<Item = &'a str>,
) -> HashMap<String, String> {
    let ids: Vec<&str> = conversation_ids
        .into_iter()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect();
    if ids.is_empty() || !db_path.is_file() {
        return HashMap::new();
    }

    let Ok(conn) = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) else {
        return HashMap::new();
    };
    let _ = conn.busy_timeout(Duration::from_millis(50));

    let Ok(mut stmt) =
        conn.prepare("SELECT title FROM conversation_summaries WHERE conversation_id = ?1")
    else {
        return HashMap::new();
    };

    let mut titles = HashMap::new();
    for id in ids {
        if titles.contains_key(id) {
            continue;
        }
        if let Ok(title) = stmt.query_row([id], |row| row.get::<_, String>(0)) {
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                titles.insert(id.to_string(), trimmed.to_string());
            }
        }
    }

    titles
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

    fn temp_db_path(label: &str) -> PathBuf {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "jeesh-agy-db-test-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("conversation_summaries.db")
    }

    #[test]
    fn loads_titles_read_only_and_skips_blank_or_missing_ids() {
        let path = temp_db_path("valid");
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "CREATE TABLE conversation_summaries (
                conversation_id TEXT PRIMARY KEY,
                title TEXT NOT NULL DEFAULT ''
            )",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO conversation_summaries (conversation_id, title) VALUES (?1, ?2)",
            ["conv-1", "Fix Sidebar Sort Order"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO conversation_summaries (conversation_id, title) VALUES (?1, ?2)",
            ["conv-blank", "   "],
        )
        .unwrap();
        drop(conn);

        let titles = load_conversation_titles(&path, ["conv-1", "conv-blank", "conv-missing"]);
        assert_eq!(titles.len(), 1);
        assert_eq!(
            titles.get("conv-1").map(String::as_str),
            Some("Fix Sidebar Sort Order")
        );

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn degrades_gracefully_when_db_missing_or_corrupt() {
        let missing = temp_db_path("missing");
        assert!(load_conversation_titles(&missing, ["conv-1"]).is_empty());

        let corrupt = temp_db_path("corrupt");
        fs::write(&corrupt, b"not a sqlite database").unwrap();
        assert!(load_conversation_titles(&corrupt, ["conv-1"]).is_empty());

        let _ = fs::remove_dir_all(missing.parent().unwrap());
        let _ = fs::remove_dir_all(corrupt.parent().unwrap());
    }
}
