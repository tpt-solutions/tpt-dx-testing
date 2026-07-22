//! Fluent JSONPath assertions for tests.
//!
//! Will provide `assert_json!(data).path("$.user.id").is_equal(1)`-style builder assertions
//! over `serde_json::Value`, with readable panic messages showing the matched path and value.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement JSONPath evaluator + assertion builder, see todo.md Phase 2.
