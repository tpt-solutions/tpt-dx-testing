# Contributing to tpt-dx-testing

Thanks for your interest in contributing! This guide covers the development workflow.

## Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- `cargo-nextest` (optional but recommended): `cargo install cargo-nextest`

## Getting started

```sh
git clone https://github.com/tpt-solutions/tpt-dx-testing.git
cd tpt-dx-testing
cargo build --workspace --all-features
cargo test --workspace --all-features
```

## Code conventions

- Edition 2021, MSRV 1.75 for most crates (3 crates require 1.85+).
- `MIT OR Apache-2.0` dual license.
- No `unsafe_code` (workspace-level deny).
- All public items need doc comments.
- Run `cargo fmt --all` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` before pushing.

## Making changes

1. Create a feature branch from `master`.
2. Make your changes with tests.
3. Ensure all checks pass:
   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-features
   cargo publish --dry-run -p <changed-crate>
   ```
4. Open a PR against `master`.

## Adding a new crate

1. Create `crates/<crate-name>/` with `Cargo.toml` and `src/lib.rs`.
2. Add to workspace `members` in root `Cargo.toml`.
3. Use `workspace.package` for shared metadata.
4. Add a `README.md` with usage examples.
5. Ensure `cargo publish --dry-run -p <crate-name>` passes.

## Testing

- Unit tests go in `src/lib.rs` under `#[cfg(test)] mod tests`.
- Integration tests go in `tests/`.
- Proc-macro crates test expansion in `tests/` (proc-macro crates can't test generated code in `lib.rs`).
- Use `#[should_panic]` for expected-panic tests.

## Commit messages

Use clear, descriptive commit messages. Prefix with the crate name when changing a single crate:

```
tpt-async-mock: add &mut self receiver support
tpt-snapshot: fix doc typo in UPDATE_SNAPSHOTS
workspace: add cargo audit to CI
```

## License

By contributing, you agree that your contributions will be dual-licensed under MIT and Apache-2.0.
