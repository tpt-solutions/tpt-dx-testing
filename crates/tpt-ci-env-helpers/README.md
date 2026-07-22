# tpt-ci-env-helpers

Detect CI providers, shard test suites, and emit JUnit XML output.

Reads standard CI environment variables (GitHub Actions, GitLab CI, Azure Pipelines,
CircleCI, Travis CI, Jenkins) to detect the current provider and provides utilities
to split test suites into shards for parallel CI jobs.

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
tpt-ci-env-helpers = "0.1.0"

# For JUnit XML output:
tpt-ci-env-helpers = { version = "0.1.0", features = ["junit"] }
```

### CI detection

```rust
use tpt_ci_env_helpers::detect_ci;

if let Some(provider) = detect_ci() {
    println!("Running on: {}", provider.name());
    println!("Detection var: {}", provider.detection_var());
}
```

### Test sharding

```rust
use tpt_ci_env_helpers::shard_tests;

let all_tests = vec!["test_a", "test_b", "test_c", "test_d", "test_e"];

// Get tests for shard 1 of 3 (0-indexed)
let my_shard = shard_tests(&all_tests, 3, 1);
```

### JUnit XML (feature = "junit")

```rust,ignore
use tpt_ci_env_helpers::{TestCase, generate_junit_xml};

let cases = vec![
    TestCase::passed("test_add", 0.001),
    TestCase::failed("test_divide", 0.002, "division by zero"),
    TestCase::skipped("test_future", 0.0, "not implemented"),
];

let xml = generate_junit_xml("my-test-suite", &cases);
std::fs::write("results.xml", xml).unwrap();
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
