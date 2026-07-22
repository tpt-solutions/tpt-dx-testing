//! Domain-specific generators for property-based testing, built on top of `proptest`.
//!
//! Will provide ready-made strategies for common test domains: valid UTF-8, bounded integer
//! ranges with sensible edge-case weighting, and valid arbitrary JSON values.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement domain strategies over `proptest::strategy::Strategy`,
// see todo.md Phase 5.
