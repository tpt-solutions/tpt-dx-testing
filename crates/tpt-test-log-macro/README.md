# tpt-test-log-macro

Attribute macro that captures tracing output and dumps it only on test failure.

Wraps `#[test]` and `#[tokio::test]` functions, capturing all `tracing` events into
a thread-local buffer. On success the buffer is discarded; on panic or `Err` it is
printed to stderr so you can debug failures without noisy logs on success.

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
tpt-test-log-macro = "0.1.0"
tracing = "0.1"
```

### Sync test

```rust,ignore
use tpt_test_log_macro::tpt_test;

#[tpt_test]
fn my_test() {
    tracing::info!("this only appears on failure");
    assert_eq!(1 + 1, 2);
}
```

### Async test

```rust,ignore
use tpt_test_log_macro::tpt_test;

#[tpt_test]
async fn my_async_test() {
    tracing::info!("captured async logs");
    assert_eq!(2 + 2, 4);
}
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
