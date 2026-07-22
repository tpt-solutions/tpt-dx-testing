# tpt-testcontainers-ext

Pre-configured, health-checked testcontainers modules for modern databases.

## Supported databases

- **SurrealDB** — `surrealdb/surrealdb:latest`, port 8000, default credentials root/root
- **Qdrant** — `qdrant/qdrant:latest`, port 6333

## Usage

```toml
[dev-dependencies]
tpt-testcontainers-ext = "0.1.0"
testcontainers = "0.23"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

### SurrealDB

```rust,ignore
use tpt_testcontainers_ext::SurrealDb;
use testcontainers::runners::AsyncRunner;

#[tokio::test]
async fn test_surrealdb() {
    let container = SurrealDb::default().start().await.unwrap();
    let port = container.get_host_port_ipv4(8000).await.unwrap();
}

// Custom credentials
let container = SurrealDb::with_credentials("admin", "secret").start().await.unwrap();
```

### Qdrant

```rust,ignore
use tpt_testcontainers_ext::Qdrant;
use testcontainers::runners::AsyncRunner;

#[tokio::test]
async fn test_qdrant() {
    let container = Qdrant::default().start().await.unwrap();
    let port = container.get_host_port_ipv4(6333).await.unwrap();
}
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
