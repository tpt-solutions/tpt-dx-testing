# tpt-assert-json-path

Fluent JSONPath assertions for tests: `assert_json!(data).path("$.user.id").is_equal(1)`.

Provides a builder API over `serde_json::Value` with readable panic messages showing
the path, expected value, and actual value.

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
tpt-assert-json-path = "0.1.0"
serde_json = "1"
```

### Basic assertions

```rust
use tpt_assert_json_path::assert_json;
use serde_json::json;

let data = json!({
    "user": {
        "id": 42,
        "name": "Alice",
        "tags": ["admin", "user"]
    }
});

assert_json!(data).path("$.user.id").is_equal(json!(42));
assert_json!(data).path("$.user.name").is_string("Alice");
assert_json!(data).path("$.user.tags").is_array();
assert_json!(data).path("$.missing").is_none();
```

### JSONPath syntax

- `$.key` — dot notation
- `$.key.subkey` — nested access
- `$[0]` — array index
- `$[-1]` — negative index (from end)
- `$["key with spaces"]` — bracket notation

### Assertion methods

| Method | Description |
|---|---|
| `.is_equal(value)` | Exact equality |
| `.is_string(s)` | String equality |
| `.is_number()` | Is a number |
| `.is_object()` | Is an object |
| `.is_array()` | Is an array |
| `.is_true()` / `.is_false()` | Boolean check |
| `.is_none()` | Null or absent |
| `.exists()` | Path exists |
| `.is_empty()` | Empty string/array/object |
| `.is_greater_than(n)` | Number comparison |
| `.is_less_than(n)` | Number comparison |
| `.contains(s)` | String contains / array contains element |
| `.matches(pattern)` | Substring match |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
