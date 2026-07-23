# Changelog

All notable changes to this workspace are documented here. Each crate also has its own
`CHANGELOG.md` in its directory.

## [0.1.0] - 2026-07-23

### Added

- **tpt-async-mock**: Type-safe mocking for `async fn` in traits with `#[automock]`.
- **tpt-snapshot**: Snapshot runtime with `assert_snapshot!`, `similar` diffing, `UPDATE_SNAPSHOTS=1`.
- **tpt-snapshot-derive**: `#[derive(Snapshot)]` for structs/enums with `skip`/`redact` attributes.
- **tpt-fixture-loader**: Declarative JSON/YAML/SQL fixture loading (compile-time + runtime).
- **tpt-testcontainers-ext**: Pre-configured testcontainers for SurrealDB and Qdrant.
- **tpt-ci-env-helpers**: CI provider detection, test sharding, JUnit XML output.
- **tpt-property-gen**: Proptest generators for UTF-8 strings, bounded ints, arbitrary JSON.
- **tpt-temp-env-async**: Safe env var mutation in parallel async tests.
- **tpt-assert-json-path**: Fluent JSONPath assertions with built-in regex matching.
- **tpt-bench-compare**: Criterion benchmark diffing with Markdown/HTML reports.
- **tpt-test-log-macro**: `#[tpt_test]` attribute macro for tracing log capture on failure.

### Fixed

- **tpt-assert-json-path**: `$[*]` wildcard now correctly returns `None` (unsupported) instead of
  silently passing through. Updated `matches()` doc to describe the full supported regex subset.
- **tpt-snapshot-derive**: `#[derive(Snapshot)]` now works on generic structs.
- **tpt-async-mock**: Methods with `&mut self` or `self` receivers now produce a clear
  `compile_error!` instead of silent miscompilation.
- **tpt-bench-compare**: Unified regression/improvement thresholds (previously inconsistent 5% vs 20%).
- **tpt-test-log-macro**: Async tests now flush captured logs on failure via `tokio::task::spawn`.
- **tpt-testcontainers-ext**: Pinned default image tags (SurrealDB `v2.3`, Qdrant `v1.13.4`) for
  reproducibility. `:latest` was non-reproducible and fragile.
- **tpt-ci-env-helpers**: `hash_index()` now uses FNV-1a hashing for stable shard assignment.
- **tpt-snapshot**: Removed unused `serde`/`serde_json` deps; fixed `UPDATE_SNSHOTS` typo.
- **tpt-property-gen**: `arb_json` strings/keys now use `arb_utf8` for full Unicode support.
- **CI**: Fixed push trigger from `main` to `master`; added `cargo audit` job.
- **MSRV**: Set per-crate `rust-version = "1.85"` for the 3 crates with edition-2024 transitive deps.
