# tpt-snapshot

Runtime support for snapshot testing: file I/O, diffing, and `UPDATE_SNAPSHOTS=1` workflow.

Works with `tpt-snapshot-derive` or any type that can produce a string representation.

## Usage

```toml
[dev-dependencies]
tpt-snapshot = "0.1.0"
tpt-snapshot-derive = "0.1.0"
```

### Basic usage

```rust,ignore
use tpt_snapshot::assert_snapshot;
use tpt_snapshot_derive::Snapshot;

#[derive(Snapshot)]
struct User {
    id: u64,
    name: String,
}

let user = User { id: 42, name: "Alice".into() };
assert_snapshot!("user_snapshot", &user.to_snapshot_string());
```

### Updating snapshots

When you intentionally change output, set the env var to update stored snapshots:

```sh
UPDATE_SNAPSHOTS=1 cargo test
```

### How it works

1. First run: snapshot file doesn't exist → creates `snapshots/<name>.snap`
2. Subsequent runs: compares actual output against stored snapshot
3. Mismatch: panics with a diff showing the difference
4. With `UPDATE_SNAPSHOTS=1`: overwrites the snapshot file instead of failing

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
