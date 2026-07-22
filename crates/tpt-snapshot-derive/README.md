# tpt-snapshot-derive

Derive human-readable, diffable snapshots for structs and enums, ignoring non-deterministic fields.

## Usage

```toml
[dev-dependencies]
tpt-snapshot-derive = "0.1.0"
```

### Basic usage

```rust,ignore
use tpt_snapshot_derive::Snapshot;

#[derive(Snapshot)]
struct User {
    id: u64,
    name: String,
}

let user = User { id: 42, name: "Alice".into() };
let snapshot = user.to_snapshot_string();
```

### Field attributes

- `#[snapshot(skip)]` — exclude field from snapshot
- `#[snapshot(redact)]` — replace value with `[REDACTED]`

```rust,ignore
#[derive(Snapshot)]
struct User {
    id: u64,
    name: String,
    #[snapshot(redact)]
    email: String,
    #[snapshot(skip)]
    created_at: String,
}
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
