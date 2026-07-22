//! Pre-configured, health-checked `testcontainers` modules for modern (2026-era) databases.
//!
//! Will wrap the `testcontainers` crate with ready-to-use images (SurrealDB, Qdrant, etc.),
//! sensible default ports/credentials, and health checks. Strictly `std`-only per the
//! platform spec's exception list.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement per-database testcontainers modules, see todo.md Phase 9.
