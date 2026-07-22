//! CI environment detection, test sharding, and JUnit XML output.
//!
//! Will read standard CI environment variables (GitHub Actions, GitLab CI) to detect the
//! current provider, split test suites into shards for parallel CI jobs, and (behind the
//! `junit` feature) emit JUnit XML reports.
//!
//! # Status
//! Scaffolding only — see `todo.md` in the workspace root for the implementation checklist.

// TODO(tpt): implement CI detection + sharding, see todo.md Phase 3.
