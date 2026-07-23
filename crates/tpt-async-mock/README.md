# tpt-async-mock

Type-safe mocking for `async fn` in traits, with correct `Send` bounds and no manual `BoxFuture` wrappers.

## Usage

```toml
[dev-dependencies]
tpt-async-mock = "0.1.0"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

### Basic usage

```rust,ignore
use tpt_async_mock::automock;

#[automock]
trait MyService {
    fn get_user(&self, id: u64) -> String;
    fn compute(&self, a: i32, b: i32) -> i32;
}

let mut mock = MockMyService::new();
mock.expect_get_user()
    .returning(|id| format!("user_{}", id));

assert_eq!(mock.get_user(42), "user_42");
```

### Async methods

```rust,ignore
use tpt_async_mock::automock;

#[automock]
trait AsyncService {
    async fn fetch(&self, url: &str) -> String;
    async fn process(&self, data: Vec<u8>) -> Result<String, String>;
}

let mut mock = MockAsyncService::new();
mock.expect_fetch()
    .returning(|url| Box::pin(async move { format!("response from {}", url) }));

// Use in tokio test
#[tokio::test]
async fn test_fetch() {
    let mut mock = MockAsyncService::new();
    mock.expect_fetch()
        .returning(|url| Box::pin(async move { format!("fetched {}", url) }));
    assert_eq!(mock.fetch("http://example.com").await, "fetched http://example.com");
}
```

### Multiple methods

```rust,ignore
#[automock]
trait MultiMethod {
    fn method_a(&self) -> i32;
    fn method_b(&self, x: i32) -> i32;
    fn method_c(&self, a: i32, b: i32, c: i32) -> i32;
}

let mut mock = MockMultiMethod::new();
mock.expect_method_a().returning(|| 42);
mock.expect_method_b().returning(|x| x * 2);
mock.expect_method_c().returning(|a, b, c| a + b + c);
```

### Unset expectations panic

```rust,ignore
#[should_panic(expected = "No expectation set")]
#[test]
fn test_no_expectation() {
    let mock = MockMyService::new();
    mock.get_user(1); // panics
}
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
