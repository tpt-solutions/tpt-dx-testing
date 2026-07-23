//! Declarative loading of JSON/YAML/SQL test fixtures into typed structs.
//!
//! Provides macros for loading fixture files at compile time and runtime functions
//! for loading at test time. Strictly `std`-only per the platform spec's exception list.
//!
//! # Examples
//!
//! ## Compile-time loading
//!
//! ```ignore
//! use serde::Deserialize;
//! use tpt_fixture_loader::load_json;
//!
//! #[derive(Deserialize, Debug)]
//! struct User {
//!     id: u64,
//!     name: String,
//! }
//!
//! let user: User = load_json!("fixtures/user.json");
//! ```
//!
//! ## Runtime loading
//!
//! ```ignore
//! use tpt_fixture_loader::{load_json_file, load_yaml_file};
//!
//! let user: serde_json::Value = load_json_file("fixtures/user.json").unwrap();
//! let config: serde_yaml::Value = load_yaml_file("fixtures/config.yaml").unwrap();
//! ```

use std::path::Path;

/// Load a JSON fixture file at compile time and deserialize it into a typed struct.
///
/// The path is relative to the crate's `Cargo.toml` directory.
///
/// # Panics
///
/// Panics at compile time if the file doesn't exist or contains invalid JSON.
///
/// ```ignore
/// let data: serde_json::Value = load_json!("fixtures/data.json");
/// ```
#[macro_export]
macro_rules! load_json {
    ($path:expr) => {
        serde_json::from_str(include_str!($path))
            .expect(concat!("Failed to parse JSON fixture: ", $path))
    };
}

/// Load a YAML fixture file at compile time and deserialize it into a typed struct.
///
/// The path is relative to the crate's `Cargo.toml` directory.
///
/// # Panics
///
/// Panics at compile time if the file doesn't exist or contains invalid YAML.
///
/// ```ignore
/// let config: serde_yaml::Value = load_yaml!("fixtures/config.yaml");
/// ```
#[macro_export]
macro_rules! load_yaml {
    ($path:expr) => {
        serde_yaml::from_str(include_str!($path))
            .expect(concat!("Failed to parse YAML fixture: ", $path))
    };
}

/// Load a SQL fixture file at compile time as a raw string.
///
/// The path is relative to the crate's `Cargo.toml` directory.
///
/// # Panics
///
/// Panics at compile time if the file doesn't exist.
///
/// ```ignore
/// let sql: &str = load_sql!("fixtures/schema.sql");
/// ```
#[macro_export]
macro_rules! load_sql {
    ($path:expr) => {
        include_str!($path)
    };
}

/// Load a JSON file at runtime and deserialize it.
///
/// # Errors
///
/// Returns an error if the file doesn't exist or contains invalid JSON.
pub fn load_json_file<T: serde::de::DeserializeOwned>(
    path: impl AsRef<Path>,
) -> Result<T, FixtureError> {
    let path = path.as_ref();
    let content = std::fs::read_to_string(path).map_err(|e| FixtureError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    serde_json::from_str(&content).map_err(|e| FixtureError::Parse {
        path: path.display().to_string(),
        format: "JSON",
        source: Box::new(e),
    })
}

/// Load a YAML file at runtime and deserialize it.
///
/// # Errors
///
/// Returns an error if the file doesn't exist or contains invalid YAML.
pub fn load_yaml_file<T: serde::de::DeserializeOwned>(
    path: impl AsRef<Path>,
) -> Result<T, FixtureError> {
    let path = path.as_ref();
    let content = std::fs::read_to_string(path).map_err(|e| FixtureError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    serde_yaml::from_str(&content).map_err(|e| FixtureError::Parse {
        path: path.display().to_string(),
        format: "YAML",
        source: Box::new(e),
    })
}

/// Load a SQL file at runtime as a raw string.
///
/// # Errors
///
/// Returns an error if the file doesn't exist or can't be read.
pub fn load_sql_file(path: impl AsRef<Path>) -> Result<String, FixtureError> {
    let path = path.as_ref();
    std::fs::read_to_string(path).map_err(|e| FixtureError::Io {
        path: path.display().to_string(),
        source: e,
    })
}

/// Errors that can occur when loading fixtures.
#[derive(Debug)]
pub enum FixtureError {
    /// File I/O error.
    Io {
        path: String,
        source: std::io::Error,
    },
    /// Parse error (JSON, YAML, etc.).
    Parse {
        path: String,
        format: &'static str,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl std::fmt::Display for FixtureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FixtureError::Io { path, source } => write!(f, "failed to read {}: {}", path, source),
            FixtureError::Parse {
                path,
                format,
                source,
            } => {
                write!(f, "failed to parse {} file {}: {}", format, path, source)
            }
        }
    }
}

impl std::error::Error for FixtureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FixtureError::Io { source, .. } => Some(source),
            FixtureError::Parse { source, .. } => Some(source.as_ref()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize, Debug, PartialEq)]
    struct TestUser {
        id: u64,
        name: String,
    }

    #[test]
    fn load_json_file_works() {
        let json = r#"{"id": 1, "name": "Alice"}"#;
        let dir = std::env::temp_dir().join("tpt_fixture_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.json");
        std::fs::write(&path, json).unwrap();

        let user: TestUser = load_json_file(&path).unwrap();
        assert_eq!(
            user,
            TestUser {
                id: 1,
                name: "Alice".into()
            }
        );

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_yaml_file_works() {
        let yaml = r#"id: 2
name: Bob"#;
        let dir = std::env::temp_dir().join("tpt_fixture_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.yaml");
        std::fs::write(&path, yaml).unwrap();

        let user: TestUser = load_yaml_file(&path).unwrap();
        assert_eq!(
            user,
            TestUser {
                id: 2,
                name: "Bob".into()
            }
        );

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_sql_file_works() {
        let sql = "SELECT * FROM users WHERE id = 1;";
        let dir = std::env::temp_dir().join("tpt_fixture_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.sql");
        std::fs::write(&path, sql).unwrap();

        let content = load_sql_file(&path).unwrap();
        assert_eq!(content, sql);

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_json_file_missing() {
        let result: Result<serde_json::Value, _> = load_json_file("/nonexistent/path.json");
        assert!(result.is_err());
    }

    #[test]
    fn load_json_file_invalid() {
        let dir = std::env::temp_dir().join("tpt_fixture_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("invalid.json");
        std::fs::write(&path, "not valid json {{{").unwrap();

        let result: Result<serde_json::Value, _> = load_json_file(&path);
        assert!(result.is_err());

        std::fs::remove_file(&path).unwrap();
    }
}
