//! Domain-specific generators for property-based testing, built on top of `proptest`.
//!
//! Provides ready-made strategies for common test domains: valid UTF-8, bounded integer
//! ranges with sensible edge-case weighting, and valid arbitrary JSON values.
//!
//! # Examples
//!
//! ```ignore
//! use proptest::prelude::*;
//! use tpt_property_gen::*;
//!
//! proptest! {
//!     #[test]
//!     fn utf8_strings_are_valid(s in arb_utf8()) {
//!         // s is always valid UTF-8
//!         assert!(std::str::from_utf8(s.as_bytes()).is_ok());
//!     }
//!
//!     #[test]
//!     fn bounded_ints_in_range(n in arb_bounded_int(0, 100)) {
//!         assert!((0..=100).contains(&n));
//!     }
//!
//!     #[test]
//!     fn json_values_are_valid(v in arb_json(5)) {
//!         // v is always valid serde_json::Value
//!         let _ = serde_json::to_string(&v);
//!     }
//! }
//! ```

use proptest::prelude::*;
use serde_json::Value;

/// Strategy for generating valid UTF-8 strings, including edge cases.
///
/// Generates strings with:
/// - Empty strings
/// - ASCII-only strings
/// - Unicode strings (including emoji, combining characters, surrogate pairs)
/// - Strings with special characters (newlines, tabs, null-like patterns)
pub fn arb_utf8() -> impl Strategy<Value = String> {
    prop_oneof![
        // Empty string
        Just(String::new()),
        // ASCII only
        "[a-zA-Z0-9 !@#$%^&*()_+\\-=\\[\\]{};':\",./<>?]{0,50}",
        // Unicode with emoji
        "[\\p{L}\\p{N}\\p{Emoji}{0,20}]",
        // Mixed ASCII + Unicode
        "[a-zA-Z0-9\\s]{0,10}[\\p{Letter}{0,5}]",
        // Strings with control characters
        "[\\t\\n\\r]{0,3}[a-zA-Z]{0,20}",
        // Just whitespace
        "[\\s]{0,10}",
    ]
}

/// Strategy for generating bounded integers with edge-case weighting.
///
/// Produces values in `[min, max]` with extra probability at boundaries:
/// `min`, `min+1`, `max-1`, `max`, and `0` (if in range).
pub fn arb_bounded_int(min: i64, max: i64) -> impl Strategy<Value = i64> {
    assert!(min <= max, "min must be <= max");
    let range = max - min;

    prop_oneof![
        // Edge cases with higher weight
        Just(min),
        Just(max),
        // min + 1 (if different from min)
        if range > 0 {
            Just(min + 1).boxed()
        } else {
            Just(min).boxed()
        },
        // max - 1 (if different from max)
        if range > 1 {
            Just(max - 1).boxed()
        } else {
            Just(max).boxed()
        },
        // 0 if in range
        if min <= 0 && 0 <= max {
            Just(0).boxed()
        } else {
            Just(min).boxed()
        },
        // Uniform random in range
        (min..=max).boxed(),
    ]
}

/// Strategy for generating valid arbitrary JSON values.
///
/// `max_depth` controls the maximum nesting depth to prevent stack overflow.
/// Returns `serde_json::Value` values that are always valid JSON.
pub fn arb_json(max_depth: u32) -> impl Strategy<Value = Value> {
    if max_depth == 0 {
        // Leaf values only
        return prop_oneof![
            prop::bool::ANY.prop_map(Value::Bool),
            any::<i64>().prop_map(|n| Value::Number(n.into())),
            arb_json_string().prop_map(Value::String),
            Just(Value::Null),
        ]
        .boxed();
    }

    prop_oneof![
        // Null
        Just(Value::Null),
        // Bool
        prop::bool::ANY.prop_map(Value::Bool),
        // Number (integer)
        any::<i64>().prop_map(|n| Value::Number(n.into())),
        // Number (float)
        any::<f64>()
            .prop_filter("finite", |f| f.is_finite())
            .prop_map(|f| {
                serde_json::Number::from_f64(f)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            }),
        // String
        arb_json_string().prop_map(Value::String),
        // Array (recursive)
        prop::collection::vec(arb_json(max_depth - 1), 0..5).prop_map(Value::Array),
        // Object (recursive)
        prop::collection::hash_map(arb_json_key(), arb_json(max_depth - 1), 0..5).prop_map(|m| {
            let map: serde_json::Map<String, Value> = m.into_iter().collect();
            Value::Object(map)
        }),
    ]
    .boxed()
}

fn arb_json_string() -> impl Strategy<Value = String> {
    arb_utf8()
}

fn arb_json_key() -> impl Strategy<Value = String> {
    arb_utf8()
}

#[cfg(test)]
mod tests {
    use super::*;

    proptest! {
        #[test]
        fn utf8_strings_are_valid(s in arb_utf8()) {
            assert!(std::str::from_utf8(s.as_bytes()).is_ok());
        }

        #[test]
        fn bounded_ints_in_range(n in arb_bounded_int(0, 100)) {
            prop_assert!((0..=100).contains(&n));
        }

        #[test]
        fn bounded_ints_negative(n in arb_bounded_int(-50, 50)) {
            prop_assert!((-50..=50).contains(&n));
        }

        #[test]
        fn bounded_ints_single_value(n in arb_bounded_int(42, 42)) {
            prop_assert_eq!(n, 42);
        }

        #[test]
        fn json_values_are_valid(v in arb_json(5)) {
            // Must serialize without error
            let s = serde_json::to_string(&v).unwrap();
            // Must deserialize back
            let _: Value = serde_json::from_str(&s).unwrap();
        }

        #[test]
        fn json_values_depth_zero(v in arb_json(0)) {
            // Depth 0 should only produce leaf values
            match v {
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
                other => prop_assert!(false, "unexpected nested value at depth 0: {:?}", other),
            }
        }
    }
}
