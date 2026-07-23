# tpt-dx-testing — implementation checklist

Master tracker for the 11-crate `tpt-dx-testing` suite. See [`spec.txt`](spec.txt) for the
original design brief. **All crates pass `cargo publish --dry-run` and are release-ready.**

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
- [x] All 11 crate directories scaffolded with real `Cargo.toml` metadata (description,
      license, repository, keywords, categories, readme) + compiling stub `lib.rs` + `README.md`
- [x] `cargo build --workspace` clean
- [x] `cargo fmt --all -- --check` clean
- [x] `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean
- [x] `cargo publish --dry-run` verified working (all 11 crates)
- [x] Replace placeholder `repository` URL with the real GitHub URL
      (`https://github.com/tpt-solutions/tpt-dx-testing`)
- [x] Per-crate `CHANGELOG.md` files created
- [x] Initial commit

## Phase 1 — tpt-temp-env-async ✅

- [x] `TempEnv` guard with global `Mutex` serializing all env mutations, `Drop` restores prior value
- [x] Both sync and `#[tokio::test]` async call sites
- [x] Stack semantics for nested guards on the same key
- [x] Unit tests incl. concurrent-thread stress test
- [x] Doctests in `lib.rs`
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-temp-env-async` clean

## Phase 2 — tpt-assert-json-path ✅

- [x] `assert_json!(value)` macro entry point + builder API
- [x] JSONPath evaluator (built-in minimal subset)
- [x] Readable panic messages showing path, expected, actual
- [x] Unit tests covering nested objects/arrays, missing paths, type mismatches
- [x] Doctests
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-assert-json-path` clean

## Phase 3 — tpt-ci-env-helpers ✅

- [x] CI provider detection (6 providers) behind `CiProvider` enum
- [x] Test-shard splitting utility
- [x] JUnit XML writer behind `junit` feature flag
- [x] Unit tests for detection logic
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-ci-env-helpers` clean
- [x] `escape_xml` gated behind `#[cfg(feature = "junit")]` to eliminate dead_code warning

## Phase 4 — tpt-test-log-macro ✅

- [x] `#[tpt_test]` attribute macro: wraps `#[test]` and `#[tokio::test]`
- [x] Tracing subscriber layer buffering events in-memory per test
- [x] On panic/`Err`, flush buffer to stdout; on success, discard
- [x] Proc-macro implementation (`syn`/`quote`), sync + async fn support
- [x] Integration tests asserting captured output
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-test-log-macro` clean

## Phase 5 — tpt-property-gen ✅

- [x] Valid UTF-8 string strategy (`arb_utf8`)
- [x] Bounded integer strategies with edge-case weighting (`arb_bounded_int`)
- [x] Valid arbitrary JSON value strategy (`arb_json`)
- [x] Unit tests using `proptest!`
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-property-gen` clean

## Phase 6 — tpt-snapshot-derive + tpt-snapshot ✅

- [x] `#[derive(Snapshot)]` + field attributes: `#[snapshot(skip)]`, `#[snapshot(redact)]`
- [x] Companion `tpt-snapshot` runtime crate (`assert_snapshot!`, `SnapshotError`, `similar` diffing)
- [x] `to_snapshot_string()` producing human-readable diffable text
- [x] `UPDATE_SNAPSHOTS=1` env var workflow
- [x] Unit + UI-style tests
- [x] `README.md` usage examples
- [x] `cargo publish --dry-run` clean for both crates

## Phase 7 — tpt-bench-compare ✅

- [x] `estimates.json` parser matching Criterion's schema
- [x] Diff two runs: percentage change, regression/improvement classification
- [x] Markdown diff report generator
- [x] Unit tests using fixture `estimates.json` files
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-bench-compare` clean

## Phase 8 — tpt-fixture-loader ✅

- [x] `serde_yaml` (via `serde_yml` actively maintained fork) for YAML
- [x] Compile-time macros (`load_json!`, `load_yaml!`, `load_sql!`) + runtime loaders
- [x] Unit tests with sample fixture files
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-fixture-loader` clean

## Phase 9 — tpt-testcontainers-ext ✅

- [x] Pinned to `testcontainers` 0.23
- [x] SurrealDB module: image, default port, health check, default credentials
- [x] Qdrant module: image, default port, health check
- [x] Extension points for adding further DB modules later
- [x] Unit tests (Docker-gated)
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-testcontainers-ext` clean

## Phase 10 — tpt-async-mock ✅

- [x] `#[automock]` proc-macro: parse trait definition, generate mock struct + trait impl
- [x] `Send`-safe `Box::pin` for async methods
- [x] Expectation/verification API (`returning`, `times`, `expect_*` builders)
- [x] Default trait implementation
- [x] `Send`-ness regression test
- [x] Unit + integration tests covering multiple trait shapes
- [x] `README.md` usage example
- [x] `cargo publish --dry-run -p tpt-async-mock` clean

## Phase 11 — Release readiness (workspace-wide) ✅

- [x] `cargo test --workspace --all-features` clean
- [x] `cargo build --workspace --no-default-features` clean
- [x] `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean
- [x] `cargo fmt --all -- --check` clean
- [x] MSRV check for 8/11 crates via CI (3 excluded: tpt-testcontainers-ext, tpt-fixture-loader, tpt-property-gen — transitive deps require edition 2024/Rust 1.85+)
- [x] Verify all 11 crate names available on crates.io — all available
- [x] `cargo publish --dry-run` clean for all 11 crates
- [x] Root `README.md` finalized with real crate table
- [x] CHANGELOG entries created per-crate
- [x] Repository URL set correctly everywhere
- [ ] Tag `v0.1.0` per crate (or workspace-wide)

## Phase 12 — Post-audit fixes (bugs, gaps, adoption)

Findings from a full source/docs/CI audit (2026-07-23). Grouped by priority; see
`C:\Users\phill\.claude\plans\review-platform-for-bugs-reflective-pebble.md` for full detail.

### Priority 1 — correctness bugs

- [ ] `tpt-assert-json-path`: `regex_matches()` (lib.rs:468-476) doesn't implement the regex
      syntax its doc comment claims (`\d`, `\w`, `\s`, `[...]`, `(...)`) — just does substring
      containment after stripping `^`/`$`. Implement the documented subset or shrink the docs.
- [ ] `tpt-assert-json-path`: `$[*]` wildcard (lib.rs:516-521) is a documented no-op — doc says
      "returns all values" but implementation just returns the current single value unchanged.
      Implement real wildcard expansion or make it explicitly unsupported (return `None`).
- [ ] `tpt-snapshot-derive`: generated `impl #name { ... }` (lib.rs:186) omits generics/where
      clauses — `#[derive(Snapshot)]` fails to compile on any generic struct. Thread
      `generics.split_for_impl()` through; add a generic-struct test case.
- [ ] `tpt-async-mock`: generated mock methods always take `&self` (lib.rs:165,175) regardless
      of the source trait's receiver — mocking `&mut self`/`self`-consuming trait methods fails
      to compile with a confusing error. Support other receivers or fail fast with a clear
      `compile_error!`; document the restriction either way.
- [ ] `tpt-bench-compare`: summary `regressions`/`improvements` counts use a ±5% threshold
      (lib.rs:178-179) while per-entry `ChangeClassification` labels use ±20% (lib.rs:160-165) —
      inconsistent classification of the same benchmark. Unify to one threshold or name both
      constants explicitly and document the relationship.

### Priority 2 — functional gaps vs. stated behavior

- [ ] `tpt-test-log-macro`: async codepath (lib.rs:105-113) has no `catch_unwind`/panic hook, so
      captured logs are never flushed on a failing async test despite docs promising it — only
      the sync path dumps on failure. Add a failing-async-test integration test to catch this.
- [ ] `tpt-testcontainers-ext`: default image tags pinned to `:latest` (non-reproducible);
      `ready_conditions()` matches specific log strings that can silently break across image
      versions. Pin default tags, make configurable via builder, add a Docker-gated integration
      test that actually starts a container (currently only metadata is unit tested).
- [ ] `tpt-ci-env-helpers`: `hash_index()` (lib.rs:142-145) is literally identity, not a hash —
      shard assignment is purely positional and reshuffles if test discovery order changes
      across platforms/runs. Rename or hash the test name string for stable assignment.
- [ ] `tpt-snapshot`: `Cargo.toml` declares unused `serde`/`serde_json` deps; doc typo
      `UPDATE_SNSHOTS` near lib.rs:205. Remove unused deps, fix typo.
- [ ] `tpt-property-gen`: `arb_json_string`/`arb_json_key` are ASCII-only despite `arb_json`'s
      doc claiming general "arbitrary JSON values". Use `arb_utf8` for strings/keys or narrow
      the doc claim.

### Priority 3 — CI / infra bugs

- [ ] CI `push` trigger targets `branches: [main]` (.github/workflows/ci.yml:5) but the repo's
      actual default branch is `master` — direct pushes to `master` never trigger CI. Fix to
      `master` (or both).
- [ ] MSRV claim (`rust-version = "1.75"` workspace-wide) doesn't hold: 3/11 crates
      (`tpt-testcontainers-ext`, `tpt-fixture-loader`, `tpt-property-gen`) are explicitly
      excluded from the CI MSRV check because transitive deps need Rust 1.85+/edition 2024.
      Bump the real floor workspace-wide or set per-crate `rust-version` overrides.
- [ ] No `cargo audit`/`cargo deny` dependency-vulnerability step in CI — add one.
- [ ] Root `README.md` status line ("all 11 crates implemented, tested, and
      `cargo publish --dry-run` ready") overstates progress — nothing is actually published to
      crates.io yet, no badges. Correct the claim or actually publish (see Phase 11 last item).
- [ ] Stray `todo copy.md` at repo root duplicates this file — leave in place per explicit
      instruction not to delete it, but note it as a known duplicate to avoid confusion.

### Priority 4 — adoption: examples, templates, automation

- [ ] Add `examples/` to the thinnest crates first (`tpt-bench-compare`, `tpt-fixture-loader`),
      then the rest — runnable `cargo run --example basic -p <crate>`.
- [ ] Add one cross-crate integration example composing 3-4 crates together in a realistic test
      (e.g. `tpt-fixture-loader` + `tpt-assert-json-path` + `tpt-snapshot` + `tpt-async-mock`) —
      highest-leverage adoption fix; nothing currently shows the crates working together.
- [ ] Convert README code examples from ` ```rust,ignore ` to real compiling doctests so
      `cargo test --doc` catches API drift; ensure CI runs `cargo test --doc`.
- [ ] Add root `CONTRIBUTING.md` (dev setup, PR process, lint/test expectations).
- [ ] Add root aggregate `CHANGELOG.md` or a README pointer to per-crate changelogs.
- [ ] Add crates.io/docs.rs/CI badges to the root README once crates are actually published.
- [ ] (Later, only if examples aren't enough) consider a `cargo-generate` template or quickstart
      script to lower time-to-first-use further.

### Proposed only — not scheduled yet

- Idea: `tpt-test-report` crate aggregating JUnit XML/snapshot diffs/bench comparisons into one
  CI-friendly HTML/Markdown summary.
- Idea: `cargo-tpt` meta-CLI to scaffold a new test with the right crate for the job.
- Idea: shared `tpt-error` convention so `FixtureError`/`SnapshotError`/etc. aren't all
  hand-rolled differently — worth standardizing before a v1.0.
