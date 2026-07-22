//! Type-safe mocking for `async fn` in traits.
//!
//! This is the hardest crate in the suite. Will use a proc-macro to generate mock structs
//! that correctly handle `Send` bounds and async lifetimes, without requiring the user to
//! write manual `BoxFuture` wrappers.
//!
//! # Status
//! Scaffolding only — this crate needs its own design pass (generated-code shape,
//! expectation/verification API, `Send`/lifetime story) before implementation starts.
//! See `todo.md` Phase 10 in the workspace root.

// TODO(tpt): design + implement async trait mocking proc-macro, see todo.md Phase 10.
