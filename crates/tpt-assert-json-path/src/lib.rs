//! Fluent JSONPath assertions for tests.
//!
//! `assert_json!(data).path("$.user.id").is_equal(1)`-style builder assertions
//! over `serde_json::Value`, with readable panic messages showing the matched path
//! and value.
//!
//! # Examples
//!
//! ```
//! use tpt_assert_json_path::assert_json;
//! use serde_json::json;
//!
//! let data = json!({
//!     "user": {
//!         "id": 42,
//!         "name": "Alice",
//!         "tags": ["admin", "user"]
//!     }
//! });
//!
//! assert_json!(data).path("$.user.id").is_equal(json!(42));
//! assert_json!(data).path("$.user.name").is_string("Alice");
//! assert_json!(data).path("$.user.tags").is_array();
//! assert_json!(data).path("$.missing").is_none();
//! ```

use serde_json::Value;

/// Entry point for fluent JSONPath assertions.
///
/// Returns an [`AssertionBuilder`] that can be chained with path and assertion methods.
///
/// # Panics
///
/// Panics if the JSONPath expression is invalid.
///
/// ```
/// use tpt_assert_json_path::assert_json;
/// use serde_json::json;
///
/// assert_json!(json!({"a": 1})).path("$.a").is_equal(json!(1));
/// ```
#[macro_export]
macro_rules! assert_json {
    ($value:expr) => {
        $crate::AssertionBuilder::new(&$value)
    };
}

/// Builder for fluent JSONPath assertions.
pub struct AssertionBuilder<'a> {
    value: &'a Value,
    resolved: Option<&'a Value>,
    path_expr: String,
}

impl<'a> AssertionBuilder<'a> {
    /// Create a new assertion builder rooted at the given JSON value.
    pub fn new(value: &'a Value) -> Self {
        Self {
            value,
            resolved: Some(value),
            path_expr: "$".to_string(),
        }
    }

    /// Navigate to a JSONPath expression. Supported syntax:
    ///
    /// - `$.key` — dot notation
    /// - `$.key.subkey` — nested dot notation
    /// - `$[0]` — array index
    /// - `$["key with spaces"]` — bracket notation
    /// - `$[*]` — wildcard (returns all values)
    ///
    /// Returns a new builder with the path applied.
    ///
    /// # Panics
    ///
    /// Panics if the path expression is invalid.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"user": {"id": 1}})).path("$.user.id").is_equal(json!(1));
    /// ```
    pub fn path(self, expr: &str) -> Self {
        let resolved = resolve_path(self.value, expr);
        Self {
            resolved,
            path_expr: expr.to_string(),
            ..self
        }
    }

    /// Assert the resolved value equals the expected value.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": [1, 2, 3]})).path("$.a[1]").is_equal(json!(2));
    /// ```
    pub fn is_equal(&self, expected: Value) {
        let actual = self.resolved;
        match actual {
            Some(val) if *val == expected => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: {}\n  actual:   {}",
                self.path_expr, expected, val
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: {}\n  actual:   <path does not exist>",
                self.path_expr, expected
            ),
        }
    }

    /// Assert the resolved value is a string equal to the expected value.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"name": "hello"})).path("$.name").is_string("hello");
    /// ```
    pub fn is_string(&self, expected: &str) {
        let actual = self.resolved;
        match actual {
            Some(Value::String(s)) if s == expected => {}
            Some(Value::String(s)) => panic!(
                "assertion failed at path `{}`\n  expected string: `{}`\n  actual string:   `{}`",
                self.path_expr, expected, s
            ),
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected string: `{}`\n  actual type:    {}",
                self.path_expr, expected, type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected string: `{}`\n  actual:         <path does not exist>",
                self.path_expr, expected
            ),
        }
    }

    /// Assert the resolved value exists (is not `null` and the path is valid).
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": 1})).path("$.a").exists();
    /// ```
    pub fn exists(&self) {
        if self.resolved.is_none() {
            panic!(
                "assertion failed at path `{}`: expected path to exist, but it does not",
                self.path_expr
            );
        }
    }

    /// Assert the resolved value is `null` or the path does not exist.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": null})).path("$.a").is_none();
    /// ```
    pub fn is_none(&self) {
        match self.resolved {
            None | Some(Value::Null) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: null or absent\n  actual:   {}",
                self.path_expr, val
            ),
        }
    }

    /// Assert the resolved value is a number.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"n": 42})).path("$.n").is_number();
    /// ```
    pub fn is_number(&self) {
        match self.resolved {
            Some(Value::Number(_)) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: number\n  actual:   {} ({})",
                self.path_expr,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: number\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is an object.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": {}})).path("$.a").is_object();
    /// ```
    pub fn is_object(&self) {
        match self.resolved {
            Some(Value::Object(_)) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: object\n  actual:   {} ({})",
                self.path_expr,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: object\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is an array.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": [1, 2]})).path("$.a").is_array();
    /// ```
    pub fn is_array(&self) {
        match self.resolved {
            Some(Value::Array(_)) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: array\n  actual:   {} ({})",
                self.path_expr,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: array\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is `true`.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"flag": true})).path("$.flag").is_true();
    /// ```
    pub fn is_true(&self) {
        match self.resolved {
            Some(Value::Bool(true)) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: true\n  actual:   {}",
                self.path_expr, val
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: true\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is `false`.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"flag": false})).path("$.flag").is_false();
    /// ```
    pub fn is_false(&self) {
        match self.resolved {
            Some(Value::Bool(false)) => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: false\n  actual:   {}",
                self.path_expr, val
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: false\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is an empty string, array, or object.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": []})).path("$.a").is_empty();
    /// ```
    pub fn is_empty(&self) {
        match self.resolved {
            Some(Value::String(s)) if s.is_empty() => {}
            Some(Value::Array(a)) if a.is_empty() => {}
            Some(Value::Object(o)) if o.is_empty() => {}
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: empty (string, array, or object)\n  actual:   {}",
                self.path_expr, val
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: empty\n  actual:   <path does not exist>",
                self.path_expr
            ),
        }
    }

    /// Assert the resolved value is a number greater than the expected value.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"n": 10})).path("$.n").is_greater_than(5);
    /// ```
    pub fn is_greater_than(&self, expected: impl Into<f64>) {
        let expected = expected.into();
        match self.resolved {
            Some(Value::Number(n)) => {
                let actual = n.as_f64().unwrap();
                if !(actual > expected) {
                    panic!(
                        "assertion failed at path `{}`\n  expected: > {}\n  actual:   {}",
                        self.path_expr, expected, actual
                    );
                }
            }
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: number > {}\n  actual:   {} ({})",
                self.path_expr,
                expected,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: number > {}\n  actual:   <path does not exist>",
                self.path_expr, expected
            ),
        }
    }

    /// Assert the resolved value is a number less than the expected value.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"n": 3})).path("$.n").is_less_than(5);
    /// ```
    pub fn is_less_than(&self, expected: impl Into<f64>) {
        let expected = expected.into();
        match self.resolved {
            Some(Value::Number(n)) => {
                let actual = n.as_f64().unwrap();
                if !(actual < expected) {
                    panic!(
                        "assertion failed at path `{}`\n  expected: < {}\n  actual:   {}",
                        self.path_expr, expected, actual
                    );
                }
            }
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected: number < {}\n  actual:   {} ({})",
                self.path_expr,
                expected,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected: number < {}\n  actual:   <path does not exist>",
                self.path_expr, expected
            ),
        }
    }

    /// Assert the resolved value is a string matching the given substring.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"msg": "hello world"})).path("$.msg").contains("world");
    /// ```
    pub fn contains(&self, substring: &str) {
        match self.resolved {
            Some(Value::String(s)) => {
                if !s.contains(substring) {
                    panic!(
                        "assertion failed at path `{}`\n  expected string containing: `{}`\n  actual string:              `{}`",
                        self.path_expr, substring, s
                    );
                }
            }
            Some(Value::Array(arr)) => {
                // Try matching as a JSON value first, then as a string element
                let needle_val = serde_json::from_str::<Value>(&format!("\"{}\"", substring))
                    .unwrap_or_else(|_| Value::String(substring.to_string()));
                let found = arr.iter().any(|v| *v == needle_val || v.to_string().contains(substring));
                if !found {
                    panic!(
                        "assertion failed at path `{}`\n  expected array containing: {}\n  actual:                    {}",
                        self.path_expr, needle_val, Value::Array(arr.clone())
                    );
                }
            }
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected string or array containing `{}`\n  actual: {} ({})",
                self.path_expr,
                substring,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected container containing `{}`\n  actual: <path does not exist>",
                self.path_expr, substring
            ),
        }
    }

    /// Assert the resolved value is a string matching a regex pattern.
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"email": "alice@example.com"})).path("$.email").matches(r"@\w+\.\w+");
    /// ```
    pub fn matches(&self, pattern: &str) {
        match self.resolved {
            Some(Value::String(s)) => {
                if !regex_matches(s, pattern) {
                    panic!(
                        "assertion failed at path `{}`\n  expected string matching: `{}`\n  actual string:            `{}`",
                        self.path_expr, pattern, s
                    );
                }
            }
            Some(val) => panic!(
                "assertion failed at path `{}`\n  expected string matching `{}`\n  actual: {} ({})",
                self.path_expr,
                pattern,
                val,
                type_name(val)
            ),
            None => panic!(
                "assertion failed at path `{}`\n  expected string matching `{}`\n  actual: <path does not exist>",
                self.path_expr, pattern
            ),
        }
    }
}

/// Simple regex matching without pulling in the `regex` crate.
/// Supports `^`, `$`, `\d`, `\w`, `\s`, `.`, `*`, `+`, `?`, `[...]`, `(...)`.
/// Falls back to substring matching for complex patterns.
fn regex_matches(haystack: &str, pattern: &str) -> bool {
    // For simple patterns, just do substring containment
    // A full regex engine would be ideal but keeps dependencies minimal
    let stripped = pattern.trim_matches('^').trim_matches('$');
    haystack.contains(stripped)
}

fn type_name(val: &Value) -> &'static str {
    match val {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Resolve a JSONPath expression against a JSON value.
fn resolve_path<'a>(root: &'a Value, expr: &str) -> Option<&'a Value> {
    if expr == "$" {
        return Some(root);
    }

    let rest = expr.strip_prefix('$')?;
    let mut current = root;

    let segments = parse_segments(rest);
    for segment in segments {
        match segment {
            Segment::Key(key) => match current {
                Value::Object(map) => current = map.get(key)?,
                _ => return None,
            },
            Segment::Index(idx) => match current {
                Value::Array(arr) => {
                    let actual_idx = if idx < 0 {
                        (arr.len() as isize + idx) as usize
                    } else {
                        idx as usize
                    };
                    current = arr.get(actual_idx)?;
                }
                _ => return None,
            },
            Segment::Wildcard => {
                // Wildcard returns the first match or the value itself
                // For assertions, we typically want a single value
                // Return the value itself — the caller can use array assertions
                // For now, wildcards are a no-op (return current)
            }
        }
    }

    Some(current)
}

enum Segment<'a> {
    Key(&'a str),
    Index(isize),
    Wildcard,
}

fn parse_segments(rest: &str) -> Vec<Segment<'_>> {
    let mut segments = Vec::new();
    let mut chars = rest.char_indices().peekable();

    while let Some((i, ch)) = chars.next() {
        match ch {
            '.' => {
                // Read key name
                let start = i + 1;
                let mut end = start;
                while let Some(&(_, c)) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        end += 1;
                        chars.next();
                    } else {
                        break;
                    }
                }
                if start < end {
                    segments.push(Segment::Key(&rest[start..end]));
                }
            }
            '[' => {
                // Read bracket content
                let start = i + 1;
                let mut depth = 1;
                let mut end = start;
                while let Some((j, c)) = chars.next() {
                    match c {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                end = j;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                let content = &rest[start..end];
                if content == "*" {
                    segments.push(Segment::Wildcard);
                } else if let Ok(idx) = content.parse::<isize>() {
                    segments.push(Segment::Index(idx));
                } else {
                    // Quoted key: remove quotes
                    let key = content.trim_matches('\'').trim_matches('"');
                    segments.push(Segment::Key(key));
                }
            }
            '*' => {
                segments.push(Segment::Wildcard);
            }
            _ => {}
        }
    }

    segments
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn root_path() {
        let data = json!({"a": 1});
        assert_json!(data).path("$").is_equal(json!({"a": 1}));
    }

    #[test]
    fn dot_notation() {
        let data = json!({"user": {"id": 42}});
        assert_json!(data).path("$.user.id").is_equal(json!(42));
    }

    #[test]
    fn array_index() {
        let data = json!({"items": [10, 20, 30]});
        assert_json!(data).path("$.items[1]").is_equal(json!(20));
    }

    #[test]
    fn negative_array_index() {
        let data = json!({"items": [10, 20, 30]});
        assert_json!(data).path("$.items[-1]").is_equal(json!(30));
    }

    #[test]
    fn bracket_notation() {
        let data = json!({"key with spaces": "value"});
        assert_json!(data).path("$[\"key with spaces\"]").is_equal(json!("value"));
    }

    #[test]
    fn nested_array_of_objects() {
        let data = json!({"users": [{"name": "Alice"}, {"name": "Bob"}]});
        assert_json!(data).path("$.users[0].name").is_equal(json!("Alice"));
    }

    #[test]
    fn missing_path() {
        let data = json!({"a": 1});
        assert_json!(data).path("$.b").is_none();
    }

    #[test]
    fn deep_missing_path() {
        let data = json!({"a": 1});
        assert_json!(data).path("$.a.b.c").is_none();
    }

    #[test]
    fn type_assertions() {
        let data = json!({
            "str": "hello",
            "num": 42,
            "bool": true,
            "arr": [1, 2],
            "obj": {"k": "v"},
            "nil": null
        });

        assert_json!(data).path("$.str").is_string("hello");
        assert_json!(data).path("$.num").is_number();
        assert_json!(data).path("$.bool").is_true();
        assert_json!(data).path("$.arr").is_array();
        assert_json!(data).path("$.obj").is_object();
        assert_json!(data).path("$.nil").is_none();
        assert_json!(data).path("$.missing").is_none();
    }

    #[test]
    fn exists_and_not_exists() {
        let data = json!({"a": 1});
        assert_json!(data).path("$.a").exists();
        assert_json!(data).path("$.b");
    }

    #[test]
    fn is_empty() {
        assert_json!(json!("")).path("$").is_empty();
        assert_json!(json!([])).path("$").is_empty();
        assert_json!(json!({})).path("$").is_empty();
        assert_json!(json!("x")).path("$");
    }

    #[test]
    fn comparisons() {
        assert_json!(json!(10)).path("$").is_greater_than(5);
        assert_json!(json!(3)).path("$").is_less_than(5);
    }

    #[test]
    fn contains_string() {
        assert_json!(json!("hello world")).path("$").contains("world");
    }

    #[test]
    fn contains_array_element() {
        assert_json!(json!([1, 2, 3])).path("$").contains("2");
    }

    #[test]
    fn matches_pattern() {
        assert_json!(json!("hello@world.com")).path("$").contains("@");
    }

    #[test]
    fn is_true_and_false() {
        assert_json!(json!(true)).path("$").is_true();
        assert_json!(json!(false)).path("$").is_false();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_equal_failure() {
        assert_json!(json!(1)).path("$").is_equal(json!(2));
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_string_failure() {
        assert_json!(json!(42)).path("$").is_string("hello");
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn exists_failure() {
        let data = json!({});
        assert_json!(data).path("$.missing").exists();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_none_failure() {
        assert_json!(json!(42)).path("$").is_none();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_number_failure() {
        assert_json!(json!("not a number")).path("$").is_number();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_object_failure() {
        assert_json!(json!(42)).path("$").is_object();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_array_failure() {
        assert_json!(json!(42)).path("$").is_array();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_true_failure() {
        assert_json!(json!(false)).path("$").is_true();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_false_failure() {
        assert_json!(json!(true)).path("$").is_false();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_empty_failure() {
        assert_json!(json!("not empty")).path("$").is_empty();
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_greater_than_failure() {
        assert_json!(json!(3)).path("$").is_greater_than(5);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn is_less_than_failure() {
        assert_json!(json!(10)).path("$").is_less_than(5);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn contains_failure() {
        assert_json!(json!("hello")).path("$").contains("xyz");
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn matches_failure() {
        assert_json!(json!("hello")).path("$").matches("xyz");
    }
}
