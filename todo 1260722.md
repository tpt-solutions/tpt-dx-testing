# tpt-dx-testing — implementation checklist

Master tracker for the 10-crate `tpt-dx-testing` suite. See [`spec.txt`](spec.txt) for the
original design brief and the approved plan for full rationale. Optimized for a
crates.io-ready release: **prepare-only** (every crate must pass `cargo publish --dry-run`;
nothing gets actually published from here).

Legend: `[x]` done · `[ ]` not started.

## Phase 0 — Workspace scaffold

- [x] `git init`
- [x] Root `Cargo.toml` workspace (`resolver = "2"`, shared `workspace.package`, workspace lints)
- [x] `LICENSE-MIT` + `LICENSE-APACHE` (dual license: MIT OR Apache-2.0)
- [x] `rust-toolchain.toml` (stable + rustfmt + clippy), MSRV target 1.75
- [x] `.gitignore` (`/target`, `Cargo.lock` — not committed, this is a library workspace)
- [x] `.github/workflows/ci.yml` — fmt, clippy, build/test matrix (linux/mac/windows), MSRV
      check, `cargo publish --dry-run` gate
- [x] Root `README.md` with crate table and dev commands
- [x] All 10 crate directories scaffolded with real `Cargo.toml` metadata (description,
      license, repository, keywords, categories, readme) + compiling stub `lib.rs` + `README.md`
- [x] `cargo build --workspace` clean
- [x] `cargo fmt --all -- --check` clean
- [x] `cargo clippy --workspace --all-targets` clean (no warnings)
- [x] `cargo publish --dry-run` verified working (spot-checked on `tpt-temp-env-async`)
- [ ] Replace placeholder `repository = "https://github.com/<you>/tpt-dx-testing"` with the
      real GitHub URL once the repo exists remotely
- [ ] Decide: single root `CHANGELOG.md` vs per-crate `CHANGELOG.md` (defaulting to per-crate
      to match independent crates.io versioning — confirm or override)
- [ ] Initial commit

## Phase 1 — tpt-temp-env-async

Safely mutate environment variables in parallel async tests.

- [ ] Design `TempEnv` guard: global `Mutex`/`RwLock` serializing all env mutations,
      `Drop` restores prior value (or removes var if previously unset)
- [ ] Support both sync and `#[tokio::test]` async call sites
- [ ] Handle nested/overlapping guards on the same key (stack semantics or panic-on-conflict — decide)
- [ ] Unit tests incl. concurrent-thread stress test proving no lost updates
- [ ] Doctests in `lib.rs` showing basic usage
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-temp-env-async` clean

## Phase 2 — tpt-assert-json-path

Fluent assertions for nested JSON.

- [ ] Design `assert_json!(value)` macro entry point + builder API
      (`.path("$.user.id").is_equal(1)`, `.exists()`, `.is_none()`, etc.)
- [ ] JSONPath evaluator: implement minimal subset needed, or wrap `serde_json_path`
      (decide build-vs-wrap; note dependency-weight tradeoff)
- [ ] Readable panic messages showing path, expected, actual
- [ ] Unit tests covering nested objects/arrays, missing paths, type mismatches
- [ ] Doctests
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-assert-json-path` clean

## Phase 3 — tpt-ci-env-helpers

Detect CI, parallelize shards, format output.

- [ ] CI provider detection (GitHub Actions, GitLab CI env vars) behind a small `CiProvider` enum
- [ ] Test-shard splitting utility (given N shards + index, filter a test list deterministically)
- [ ] JUnit XML writer behind `junit` feature flag
- [ ] Unit tests for detection logic (env-var mocking — reuse `tpt-temp-env-async` once it exists)
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-ci-env-helpers` clean

## Phase 4 — tpt-test-log-macro

Auto-initialize tracing capture, dump only on failure.

- [ ] Design `#[tpt_test]` attribute macro: wraps `#[test]` and `#[tokio::test]` bodies
- [ ] Install a `tracing_subscriber::Layer` that buffers events in-memory per test
- [ ] On panic or `Err` return, flush buffer to stdout; on success, discard
- [ ] Proc-macro implementation (`syn`/`quote`), handling both sync fn and `async fn` inputs
- [ ] Integration tests asserting captured output appears only on failure
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-test-log-macro` clean

## Phase 5 — tpt-property-gen

Advanced generators for property-based testing.

- [ ] Valid UTF-8 string strategy (including edge cases: empty, emoji, combining chars)
- [ ] Bounded integer strategies with edge-case weighting (0, min, max, boundaries)
- [ ] Valid arbitrary JSON value strategy (recursive, depth-bounded to avoid stack overflow)
- [ ] Unit tests using `proptest!` to sanity-check each generator's output is always valid
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-property-gen` clean

## Phase 6 — tpt-snapshot-derive

Instant snapshot testing for complex structs/enums.

- [ ] Design `#[derive(Snapshot)]` + field attributes: `#[snapshot(skip)]`, `#[snapshot(redact)]`
- [ ] Decide: diffing logic (via `similar`) ships in this crate, or split into a companion
      `tpt-snapshot` runtime crate consumed by the derive's generated code (proc-macro crates
      can't cleanly re-export runtime deps to the caller)
- [ ] Generated `to_snapshot_string()`/similar method producing human-readable diffable text
- [ ] Snapshot file read/write/update workflow (e.g. `UPDATE_SNAPSHOTS=1` env var convention)
- [ ] Unit + UI-style tests (derive on structs, enums, nested types)
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-snapshot-derive` clean

## Phase 7 — tpt-bench-compare

Compare Criterion benchmarks between git branches.

- [ ] `estimates.json` parser matching Criterion's schema
- [ ] Diff two runs: percentage change, regression/improvement classification, confidence
- [ ] Markdown report generator; HTML report generator
- [ ] Git branch checkout/run orchestration helper (or leave as BYO — decide scope)
- [ ] Unit tests using fixture `estimates.json` files
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-bench-compare` clean

## Phase 8 — tpt-fixture-loader (std-only, per spec exception)

Declarative loading of JSON/YAML/SQL test fixtures.

- [ ] Confirm YAML dependency: `serde_yaml` (unmaintained upstream) vs an actively maintained
      alternative — decide before shipping
- [ ] Macro/build-script design for reading fixture files and generating typed structs
- [ ] SQL fixture support: define scope (raw SQL execution helper vs typed row structs)
- [ ] Injection helpers for test databases / in-memory stores
- [ ] Unit tests with sample fixture files under `tests/fixtures/`
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-fixture-loader` clean

## Phase 9 — tpt-testcontainers-ext (std-only, per spec exception)

Pre-configured testcontainers for modern 2026 DBs.

- [ ] Confirm current `testcontainers` crate major version and API shape (pinned 0.23 at
      scaffold time — re-verify before deep implementation)
- [ ] SurrealDB module: image, default port, health check, default credentials
- [ ] Qdrant module: image, default port, health check
- [ ] Extension points for adding further DB modules later
- [ ] Integration tests gated behind a `docker` feature/CI job (requires Docker daemon)
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-testcontainers-ext` clean

## Phase 10 — tpt-async-mock (hardest crate — build last)

Type-safe mocking for `async fn` in traits.

- [ ] Design pass before coding: generated-code shape, expectation/verification API surface
      (e.g. `.expect_method().returning(...).times(1)`), `Send`/lifetime handling strategy
- [ ] Proc-macro: parse trait definition, generate mock struct + trait impl
- [ ] Correctly handle `Send` bounds without requiring manual `BoxFuture` wrappers from the user
- [ ] Handle trait methods with lifetimes, generics, and default methods
- [ ] Expectation/call-recording API + verification on drop or explicit `.verify()`
- [ ] `Send`-ness regression test: `fn assert_send<T: Send>() {}` against a generated mock
      used inside an actual `#[tokio::test]`
- [ ] Unit + integration tests covering multiple trait shapes
- [ ] `README.md` usage example
- [ ] `cargo publish --dry-run -p tpt-async-mock` clean

## Phase 11 — Release readiness (workspace-wide)

- [ ] `cargo test --workspace --all-features` clean
- [ ] `cargo build --workspace --no-default-features` clean (feature-gating is real, not decorative)
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --all -- --check` clean
- [ ] `cargo +1.75.0 check --workspace` (MSRV) clean
- [ ] Verify all 10 crate names are actually available on crates.io (query the crates.io API,
      don't assume)
- [ ] `cargo publish --dry-run -p <crate>` clean for all 10 crates
- [ ] Root `README.md` finalized, per-crate `README.md`s finalized with real usage examples
      (no more "scaffolding only" notices)
- [ ] CHANGELOG entries per the decision made in Phase 0
- [ ] Swap placeholder GitHub `repository` URL for the real one everywhere
- [ ] Tag `v0.1.0` per crate (or workspace-wide, depending on CHANGELOG decision)
