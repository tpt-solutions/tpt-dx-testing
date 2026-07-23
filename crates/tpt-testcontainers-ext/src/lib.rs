//! Pre-configured, health-checked `testcontainers` modules for modern (2026-era) databases.
//!
//! Wraps the `testcontainers` crate with ready-to-use images for SurrealDB and Qdrant,
//! sensible default ports/credentials, and health checks. Strictly `std`-only per the
//! platform spec's exception list.
//!
//! # Examples
//!
//! ```ignore
//! use tpt_testcontainers_ext::SurrealDb;
//! use testcontainers::runners::AsyncRunner;
//!
//! #[tokio::test]
//! async fn test_surrealdb() {
//!     let container = SurrealDb::default().start().await.unwrap();
//!     let host_addr = container.get_host_addr().await.unwrap();
//!     let port = container.get_host_port_ipv4(8000).await.unwrap();
//! }
//! ```

use std::borrow::Cow;
use testcontainers::core::{ContainerPort, WaitFor};
use testcontainers::Image;

const SURREALDB_IMAGE: &str = "surrealdb/surrealdb";
const SURREALDB_TAG: &str = "v2.3";
const SURREALDB_PORT: u16 = 8000;

    /// Pre-configured SurrealDB testcontainer.
    ///
    /// Uses the `surrealdb/surrealdb:v2.3` image with default credentials
    /// (root/root) and port 8000. Override with [`SurrealDb::with_tag`].
#[derive(Debug, Clone)]
pub struct SurrealDb {
    tag: String,
    credentials: (String, String),
}

impl Default for SurrealDb {
    fn default() -> Self {
        Self {
            tag: SURREALDB_TAG.to_string(),
            credentials: ("root".to_string(), "root".to_string()),
        }
    }
}

impl SurrealDb {
    /// Create a new SurrealDB container with custom credentials.
    pub fn with_credentials(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            credentials: (username.into(), password.into()),
            ..Default::default()
        }
    }

    /// Set a custom image tag.
    pub fn with_tag(tag: impl Into<String>) -> Self {
        Self {
            tag: tag.into(),
            ..Default::default()
        }
    }

    /// Get the default port (8000).
    pub fn default_port() -> u16 {
        SURREALDB_PORT
    }

    /// Get the credentials (username, password).
    pub fn credentials(&self) -> (&str, &str) {
        (&self.credentials.0, &self.credentials.1)
    }
}

impl Image for SurrealDb {
    fn name(&self) -> &str {
        SURREALDB_IMAGE
    }

    fn tag(&self) -> &str {
        &self.tag
    }

    fn ready_conditions(&self) -> Vec<WaitFor> {
        vec![WaitFor::message_on_stderr("Ready for connections")]
    }

    fn cmd(&self) -> impl IntoIterator<Item = impl Into<Cow<'_, str>>> {
        vec![
            Cow::Borrowed("start"),
            Cow::Owned(format!("--user={}", self.credentials.0)),
            Cow::Owned(format!("--pass={}", self.credentials.1)),
        ]
    }

    fn expose_ports(&self) -> &[ContainerPort] {
        &[ContainerPort::Tcp(SURREALDB_PORT)]
    }
}

const QDRANT_IMAGE: &str = "qdrant/qdrant";
const QDRANT_TAG: &str = "v1.13.4";
const QDRANT_PORT: u16 = 6333;

    /// Pre-configured Qdrant testcontainer.
    ///
    /// Uses the `qdrant/qdrant:v1.13.4` image with default port 6333.
    /// Override with [`Qdrant::with_tag`].
#[derive(Debug, Clone)]
pub struct Qdrant {
    tag: String,
}

impl Default for Qdrant {
    fn default() -> Self {
        Self {
            tag: QDRANT_TAG.to_string(),
        }
    }
}

impl Qdrant {
    /// Set a custom image tag.
    pub fn with_tag(tag: impl Into<String>) -> Self {
        Self { tag: tag.into() }
    }

    /// Get the default port (6333).
    pub fn default_port() -> u16 {
        QDRANT_PORT
    }
}

impl Image for Qdrant {
    fn name(&self) -> &str {
        QDRANT_IMAGE
    }

    fn tag(&self) -> &str {
        &self.tag
    }

    fn ready_conditions(&self) -> Vec<WaitFor> {
        vec![WaitFor::message_on_stderr("Actix runtime found")]
    }

    fn expose_ports(&self) -> &[ContainerPort] {
        &[ContainerPort::Tcp(QDRANT_PORT)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surrealdb_defaults() {
        let db = SurrealDb::default();
        assert_eq!(db.name(), "surrealdb/surrealdb");
        assert_eq!(db.tag(), "v2.3");
        assert_eq!(SurrealDb::default_port(), 8000);
        assert_eq!(db.credentials(), ("root", "root"));
    }

    #[test]
    fn surrealdb_custom_credentials() {
        let db = SurrealDb::with_credentials("admin", "secret");
        assert_eq!(db.credentials(), ("admin", "secret"));
    }

    #[test]
    fn surrealdb_custom_tag() {
        let db = SurrealDb::with_tag("v2.0");
        assert_eq!(db.tag(), "v2.0");
    }

    #[test]
    fn qdrant_defaults() {
        let q = Qdrant::default();
        assert_eq!(q.name(), "qdrant/qdrant");
        assert_eq!(q.tag(), "v1.13.4");
        assert_eq!(Qdrant::default_port(), 6333);
    }

    #[test]
    fn qdrant_custom_tag() {
        let q = Qdrant::with_tag("v1.8");
        assert_eq!(q.tag(), "v1.8");
    }

    #[test]
    fn surrealdb_expose_ports() {
        let db = SurrealDb::default();
        let ports = db.expose_ports();
        assert_eq!(ports.len(), 1);
    }

    #[test]
    fn qdrant_expose_ports() {
        let q = Qdrant::default();
        let ports = q.expose_ports();
        assert_eq!(ports.len(), 1);
    }
}
