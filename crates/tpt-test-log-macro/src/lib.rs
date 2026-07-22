//! `#[tpt_test]` attribute macro: capture `tracing` output in a buffer and only print it if
//! the wrapped test panics or returns `Err`.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement `#[tpt_test]` proc-macro wrapping `#[test]`/`#[tokio::test]`,
// see todo.md Phase 4.
