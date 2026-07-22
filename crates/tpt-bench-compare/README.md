# tpt-bench-compare

Compare Criterion benchmark results between git branches and generate a diff report.

## Usage

```toml
[dev-dependencies]
tpt-bench-compare = "0.1.0"
```

### Parse and compare

```rust,ignore
use tpt_bench_compare::*;

let base = parse_estimates(&std::fs::read_to_string("base/estimates.json").unwrap()).unwrap();
let head = parse_estimates(&std::fs::read_to_string("head/estimates.json").unwrap()).unwrap();

let result = compare(&base, &head);
let report = generate_markdown_report(&result);
std::fs::write("bench-report.md", report).unwrap();
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
