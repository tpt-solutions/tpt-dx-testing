# tpt-property-gen

Domain-specific proptest generators: valid UTF-8, bounded integers, valid JSON.

Built on top of `proptest`, providing ready-made strategies for common test domains
with sensible edge-case weighting.

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
tpt-property-gen = "0.1.0"
proptest = "1"
serde_json = "1"
```

### Valid UTF-8 strings

```rust,ignore
use proptest::prelude::*;
use tpt_property_gen::arb_utf8;

proptest! {
    #[test]
    fn utf8_is_always_valid(s in arb_utf8()) {
        assert!(std::str::from_utf8(s.as_bytes()).is_ok());
    }
}
```

### Bounded integers with edge-case weighting

```rust,ignore
use proptest::prelude::*;
use tpt_property_gen::arb_bounded_int;

proptest! {
    #[test]
    fn ints_in_range(n in arb_bounded_int(0, 100)) {
        assert!((0..=100).contains(&n));
    }
}
```

### Valid arbitrary JSON

```rust,ignore
use proptest::prelude::*;
use tpt_property_gen::arb_json;

proptest! {
    #[test]
    fn json_is_valid(v in arb_json(5)) {
        let s = serde_json::to_string(&v).unwrap();
        let _: serde_json::Value = serde_json::from_str(&s).unwrap();
    }
}
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT) at your option.
