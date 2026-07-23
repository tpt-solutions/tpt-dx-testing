//! Runtime support for snapshot testing.
//!
//! Provides file I/O, diffing via `similar`, and the `UPDATE_SNAPSHOTS=1` env var
//! convention for updating stored snapshots. Works with [`tpt_snapshot_derive::Snapshot`]
//! or any type that can produce a string representation.
//!
//! # Examples
//!
//! ```ignore
//! use tpt_snapshot::assert_snapshot;
//!
//! // Compare against stored snapshot, update if UPDATE_SNAPSHOTS=1
//! assert_snapshot!("my_snapshot", "actual output");
//! ```

use similar::{ChangeTag, TextDiff};
use std::path::{Path, PathBuf};

/// Returns `true` if the `UPDATE_SNAPSHOTS` env var is set to `"1"` or `"true"`.
pub fn should_update() -> bool {
    match std::env::var("UPDATE_SNAPSHOTS") {
        Ok(val) => val == "1" || val.eq_ignore_ascii_case("true"),
        Err(_) => false,
    }
}

/// Determine the snapshot directory for a given source file.
///
/// By default, snapshots are stored in a `snapshots/` directory adjacent to the
/// source file. This can be overridden by setting `SNAPSHOT_DIR` env var.
pub fn snapshot_dir_for_file(source_file: &str) -> PathBuf {
    if let Ok(dir) = std::env::var("SNAPSHOT_DIR") {
        return PathBuf::from(dir);
    }
    let source = Path::new(source_file);
    source.parent().unwrap_or(Path::new(".")).join("snapshots")
}

/// Compute a snapshot file path from a snapshot name.
///
/// The name is sanitized and `.snap` is appended.
pub fn snapshot_path(dir: &Path, name: &str) -> PathBuf {
    let sanitized: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    dir.join(format!("{}.snap", sanitized))
}

/// Read a stored snapshot file, returning `None` if it doesn't exist.
pub fn read_snapshot(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Write a snapshot to a file, creating parent directories as needed.
pub fn write_snapshot(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format!("{}\n", content))
}

/// Compare actual output against a stored snapshot.
///
/// - If the snapshot file doesn't exist and `UPDATE_SNAPSHOTS=1`, writes it and returns `Ok(())`.
/// - If the snapshot file doesn't exist and `UPDATE_SNAPSHOTS` is not set, returns an error.
/// - If the snapshot file exists and matches, returns `Ok(())`.
/// - If the snapshot file exists and differs, returns an error with the diff.
pub fn assert_snapshot_matches(
    snapshot_name: &str,
    actual: &str,
    source_file: &str,
) -> Result<(), SnapshotError> {
    let dir = snapshot_dir_for_file(source_file);
    let path = snapshot_path(&dir, snapshot_name);

    match read_snapshot(&path) {
        Some(stored) => {
            let stored_trimmed = stored.trim_end();
            let actual_trimmed = actual.trim_end();
            if stored_trimmed == actual_trimmed {
                Ok(())
            } else if should_update() {
                write_snapshot(&path, actual.trim_end()).map_err(|e| SnapshotError::Io {
                    path: path.clone(),
                    source: e,
                })?;
                Ok(())
            } else {
                Err(SnapshotError::Mismatch {
                    name: snapshot_name.to_string(),
                    path,
                    diff: make_diff(stored_trimmed, actual_trimmed),
                })
            }
        }
        None => {
            if should_update() {
                write_snapshot(&path, actual.trim_end()).map_err(|e| SnapshotError::Io {
                    path: path.clone(),
                    source: e,
                })?;
                Ok(())
            } else {
                Err(SnapshotError::NotFound {
                    name: snapshot_name.to_string(),
                    path,
                })
            }
        }
    }
}

/// Errors from snapshot comparison.
#[derive(Debug)]
pub enum SnapshotError {
    /// Snapshot file not found and UPDATE_SNAPSHOTS not set.
    NotFound { name: String, path: PathBuf },
    /// Snapshot content doesn't match.
    Mismatch {
        name: String,
        path: PathBuf,
        diff: String,
    },
    /// I/O error reading/writing snapshot file.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SnapshotError::NotFound { name, path } => {
                write!(
                    f,
                    "snapshot `{}` not found at `{}`\n\n\
                     Set UPDATE_SNAPSHOTS=1 to create it.",
                    name,
                    path.display()
                )
            }
            SnapshotError::Mismatch { name, path, diff } => {
                write!(
                    f,
                    "snapshot `{}` at `{}` differs:\n\n{}",
                    name,
                    path.display(),
                    diff
                )
            }
            SnapshotError::Io { path, source } => {
                write!(
                    f,
                    "I/O error with snapshot at `{}`: {}",
                    path.display(),
                    source
                )
            }
        }
    }
}

impl std::error::Error for SnapshotError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SnapshotError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Generate a human-readable diff between expected and actual content.
pub fn make_diff(expected: &str, actual: &str) -> String {
    let diff = TextDiff::from_lines(expected, actual);
    let mut output = String::new();

    for change in diff.iter_all_changes() {
        let sign = match change.tag() {
            ChangeTag::Delete => "-",
            ChangeTag::Insert => "+",
            ChangeTag::Equal => " ",
        };
        output.push_str(sign);
        output.push_str(change.as_str().unwrap_or(""));
    }

    output
}

/// Assert that `actual` matches the stored snapshot with the given `name`.
///
/// The snapshot file is stored relative to the source file (in `snapshots/` by default).
/// Set `UPDATE_SNAPSHOTS=1` to create or update the snapshot file.
///
/// # Panics
///
/// Panics if the snapshot doesn't match and `UPDATE_SNAPSHOTS` is not set.
///
/// ```ignore
/// use tpt_snapshot::assert_snapshot;
///
/// assert_snapshot!("my_test", "expected output");
/// ```
#[macro_export]
macro_rules! assert_snapshot {
    ($name:expr, $actual:expr) => {
        $crate::assert_snapshot_matches($name, $actual, file!())
            .expect("snapshot assertion failed");
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn should_update_default() {
        assert!(!should_update());
    }

    #[test]
    fn snapshot_path_sanitizes_name() {
        let dir = Path::new("/tmp/snapshots");
        let path = snapshot_path(dir, "my test/name");
        assert_eq!(path, PathBuf::from("/tmp/snapshots/my_test_name.snap"));
    }

    #[test]
    fn read_nonexistent_returns_none() {
        assert!(read_snapshot(Path::new("/nonexistent/snap.snap")).is_none());
    }

    #[test]
    fn write_and_read_snapshot() {
        let dir = std::env::temp_dir().join("tpt_snapshot_test");
        let path = snapshot_path(&dir, "test_write");

        write_snapshot(&path, "hello world").unwrap();
        let content = read_snapshot(&path).unwrap();
        assert_eq!(content, "hello world\n");

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn diff_shows_changes() {
        let diff = make_diff("line1\nline2\n", "line1\nline3\n");
        assert!(diff.contains("-line2"));
        assert!(diff.contains("+line3"));
    }
}
