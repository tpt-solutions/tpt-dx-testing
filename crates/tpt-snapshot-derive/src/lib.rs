//! `#[derive(Snapshot)]`: human-readable, diffable text snapshots for structs/enums.
//!
//! Will support field attributes such as `#[snapshot(skip)]` and `#[snapshot(redact)]` to
//! exclude non-deterministic fields (timestamps, UUIDs) from the generated snapshot text.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement `#[derive(Snapshot)]` + field attributes, see todo.md Phase 6.
// TODO(tpt): decide whether snapshot diffing (via `similar`) ships in this crate or a
// companion `tpt-snapshot` runtime crate — see todo.md open item.
