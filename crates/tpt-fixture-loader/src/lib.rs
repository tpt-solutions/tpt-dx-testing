//! Declarative loading of JSON/YAML/SQL test fixtures into typed structs.
//!
//! Will provide a macro that reads fixture files (at compile time where practical) and
//! generates typed Rust structs, with helpers to inject fixture data into test databases or
//! in-memory stores. Strictly `std`-only per the platform spec's exception list.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement fixture-loading macro + typed struct generation, see todo.md Phase 8.
// TODO(tpt): confirm `serde_yaml` (unmaintained upstream) vs an actively maintained YAML
// crate before shipping — see todo.md open item.
