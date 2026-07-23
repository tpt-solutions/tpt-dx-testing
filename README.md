# tpt-dx-testing

[![CI](https://github.com/tpt-solutions/tpt-dx-testing/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-dx-testing/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)
[![Rust 1.75+](https://img.shields.io/badge/MSRV-1.75+-orange.svg)](rust-toolchain.toml)

A suite of Rust crates that remove the daily-pain points of writing tests: async trait
mocking, snapshot testing, fixture loading, testcontainers wrapping, CI helpers,
property-based generators, safe env-var mutation, fluent JSON assertions, benchmark
diffing, and log-capture-on-failure.

**Core philosophy:** ergonomics over performance. Macros hide boilerplate. Everything
integrates cleanly with `tokio` and `cargo-nextest`.

> **Status:** all 11 crates implemented, tested, and `cargo publish --dry-run` ready. Not yet published to crates.io.

## Crates

| Crate | Purpose |
| --- | --- |
| [`tpt-async-mock`](crates/tpt-async-mock) | Type-safe mocking for `async fn` in traits |
| [`tpt-snapshot`](crates/tpt-snapshot) | Snapshot runtime: `assert_snapshot!`, diffing, `UPDATE_SNAPSHOTS=1` workflow |
| [`tpt-snapshot-derive`](crates/tpt-snapshot-derive) | `#[derive(Snapshot)]` for structs/enums |
| [`tpt-fixture-loader`](crates/tpt-fixture-loader) | Declarative JSON/YAML/SQL test fixtures |
| [`tpt-testcontainers-ext`](crates/tpt-testcontainers-ext) | Pre-configured testcontainers for modern DBs |
| [`tpt-ci-env-helpers`](crates/tpt-ci-env-helpers) | CI detection, sharding, JUnit XML output |
| [`tpt-property-gen`](crates/tpt-property-gen) | Domain-specific proptest generators |
| [`tpt-temp-env-async`](crates/tpt-temp-env-async) | Safe env var mutation in parallel async tests |
| [`tpt-assert-json-path`](crates/tpt-assert-json-path) | Fluent assertions for nested JSON |
| [`tpt-bench-compare`](crates/tpt-bench-compare) | Compare Criterion benchmarks across branches |
| [`tpt-test-log-macro`](crates/tpt-test-log-macro) | Capture tracing logs, dump only on failure |

## Workspace conventions

- Edition 2021, MSRV 1.75 (checked in CI).
- `MIT OR Apache-2.0` dual license across every crate.
- Minimal default features; heavier dependencies (async runtimes, serde, JUnit output, etc.)
  are opt-in via feature flags.
- Every crate must pass `cargo publish --dry-run` before being marked release-ready.

## Development

```sh
cargo build --workspace --all-features
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for the workspace-level changelog, or per-crate
`CHANGELOG.md` files for crate-specific history.
