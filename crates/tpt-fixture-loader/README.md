# tpt-fixture-loader

Declarative loading of JSON/YAML/SQL test fixtures into typed structs.

## Usage

```toml
[dev-dependencies]
tpt-fixture-loader = "0.1.0"
```

### Compile-time macros

```rust,ignore
use serde::Deserialize;
use tpt_fixture_loader::{load_json, load_yaml, load_sql};

#[derive(Deserialize)]
struct User { id: u64, name: String }

let user: User = load_json!("fixtures/user.json");
let config: serde_yaml::Value = load_yaml!("fixtures/config.yaml");
let sql: &str = load_sql!("fixtures/schema.sql");
```

### Runtime loading

```rust,ignore
use tpt_fixture_loader::{load_json_file, load_yaml_file, load_sql_file};

let user: User = load_json_file("fixtures/user.json").unwrap();
let config: serde_yaml::Value = load_yaml_file("fixtures/config.yaml").unwrap();
let sql = load_sql_file("fixtures/schema.sql").unwrap();
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
