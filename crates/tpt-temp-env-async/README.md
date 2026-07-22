# tpt-temp-env-async

Safely mutate environment variables in parallel async tests without races.

`std::env::set_var` is process-global and unsynchronized, making it unsafe to use directly
across tests that run concurrently under `cargo test` or `cargo-nextest`. This crate provides
a `Drop`-based guard that serializes mutations through a global lock and restores prior values
automatically.

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
tpt-temp-env-async = "0.1.0"
```

### Basic usage

```rust
use tpt_temp_env_async::TempEnv;

let _guard = TempEnv::set("MY_VAR", "hello");
assert_eq!(std::env::var("MY_VAR").unwrap(), "hello");
// _guard drops here, restoring MY_VAR to its prior state
```

### Overlapping guards (stack semantics)

```rust
use tpt_temp_env_async::TempEnv;

let _outer = TempEnv::set("MY_VAR", "first");
assert_eq!(std::env::var("MY_VAR").unwrap(), "first");

{
    let _inner = TempEnv::set("MY_VAR", "second");
    assert_eq!(std::env::var("MY_VAR").unwrap(), "second");
} // _inner drops, restoring to "first"

assert_eq!(std::env::var("MY_VAR").unwrap(), "first");
```

### Removing a variable

```rust
use tpt_temp_env_async::TempEnv;

std::env::set_var("TEMPORARY", "value");
let _guard = TempEnv::remove("TEMPORARY");
assert!(std::env::var("TEMPORARY").is_err());
// _guard drops, restoring TEMPORARY to "value"
```

### Batch operations

```rust
use tpt_temp_env_async::TempEnvBatch;

let _batch = TempEnvBatch::set_multiple([
    ("API_KEY", "test-key"),
    ("LOG_LEVEL", "debug"),
]);
// Both variables are set; both restored on drop
```

### Async usage

Works identically in async contexts — the lock is held only during set/drop,
never across await points.

```no_run
# async fn example() {
use tpt_temp_env_async::TempEnv;

let _guard = TempEnv::set("API_KEY", "test-key");
// ... run async tests ...
# }
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
