//! Safely mutate environment variables in parallel async tests.
//!
//! `std::env::set_var` is process-global and unsynchronized, which makes it unsafe to use
//! directly across tests that run concurrently under `cargo test` or `cargo-nextest`. This
//! crate will provide a `Drop`-based guard, serialized through a global lock, that mutates
//! and restores env vars safely across parallel and async test execution.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement `TempEnv` guard type backed by a global `std::sync::Mutex`/`RwLock`,
// see todo.md Phase 1.
