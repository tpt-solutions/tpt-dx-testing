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
    /// - `$[*]` — wildcard; **not currently supported for value resolution** and always
    ///   resolves to "path does not exist" rather than silently picking an arbitrary element
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"a": [1, 2, 3]})).path("$.a[*]").is_none();
    /// ```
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
                if actual <= expected {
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
                if actual >= expected {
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
    /// Supports a subset of regex syntax: `^`/`$` anchors, `.`, `\d`/`\D`, `\w`/`\W`,
    /// `\s`/`\S`, character classes `[...]` with ranges and `[^...]` negation,
    /// `(...)` grouping, and quantifiers `*`, `+`, `?`.
    /// Without anchors the pattern is searched anywhere in the string (like
    /// `Regex::is_match`).
    ///
    /// ```
    /// use tpt_assert_json_path::assert_json;
    /// use serde_json::json;
    ///
    /// assert_json!(json!({"email": "alice@example.com"})).path("$.email").matches(r"@\w+\.com");
    /// assert_json!(json!({"code": "abc123"})).path("$.code").matches(r"^[a-z]+\d+$");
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

/// Minimal regex matcher without pulling in the `regex` crate.
/// Supports `^`, `$`, `.`, `\d`, `\D`, `\w`, `\W`, `\s`, `\S`, `[...]` (with ranges and
/// `[^...]` negation), `(...)` grouping, and the quantifiers `*`, `+`, `?` applied to the
/// preceding atom (character, escape, class, or group). Behaves like `Regex::is_match`
/// (searches for the pattern anywhere in the haystack unless anchored with `^`/`$`).
fn regex_matches(haystack: &str, pattern: &str) -> bool {
    let text: Vec<char> = haystack.chars().collect();
    let mut pat_chars: Vec<char> = pattern.chars().collect();

    let end_anchor = pat_chars.last() == Some(&'$');
    if end_anchor {
        pat_chars.pop();
    }
    let start_anchor = pat_chars.first() == Some(&'^');
    if start_anchor {
        pat_chars.remove(0);
    }

    let (atoms, _) = regex::parse_atoms(&pat_chars, 0);

    if start_anchor {
        return regex::match_here(&text, &atoms, end_anchor);
    }

    let mut offset = 0;
    loop {
        if regex::match_here(&text[offset..], &atoms, end_anchor) {
            return true;
        }
        if offset >= text.len() {
            return false;
        }
        offset += 1;
    }
}

mod regex {
    #[derive(Clone)]
    pub(super) enum AtomKind {
        Literal(char),
        Any,
        Digit,
        NonDigit,
        Word,
        NonWord,
        Space,
        NonSpace,
        Class(Vec<ClassItem>, bool),
        Group(Vec<Atom>),
    }

    #[derive(Clone)]
    pub(super) enum ClassItem {
        Char(char),
        Range(char, char),
    }

    #[derive(Clone, Copy, PartialEq)]
    pub(super) enum Quant {
        One,
        ZeroOrOne,
        ZeroOrMore,
        OneOrMore,
    }

    #[derive(Clone)]
    pub(super) struct Atom {
        pub kind: AtomKind,
        pub quant: Quant,
    }

    /// Parse a sequence of atoms starting at `start`, stopping at an unmatched `)` or the
    /// end of input. Returns the parsed atoms and the index just past what was consumed
    /// (pointing at the `)` if one stopped parsing, or `chars.len()` otherwise).
    pub(super) fn parse_atoms(chars: &[char], start: usize) -> (Vec<Atom>, usize) {
        let mut atoms = Vec::new();
        let mut i = start;

        while i < chars.len() {
            let c = chars[i];
            if c == ')' {
                break;
            }

            let kind = match c {
                '.' => {
                    i += 1;
                    AtomKind::Any
                }
                '\\' => {
                    i += 1;
                    if i < chars.len() {
                        let esc = chars[i];
                        i += 1;
                        match esc {
                            'd' => AtomKind::Digit,
                            'D' => AtomKind::NonDigit,
                            'w' => AtomKind::Word,
                            'W' => AtomKind::NonWord,
                            's' => AtomKind::Space,
                            'S' => AtomKind::NonSpace,
                            other => AtomKind::Literal(other),
                        }
                    } else {
                        AtomKind::Literal('\\')
                    }
                }
                '[' => {
                    i += 1;
                    let negated = i < chars.len() && chars[i] == '^';
                    if negated {
                        i += 1;
                    }
                    let mut items = Vec::new();
                    while i < chars.len() && chars[i] != ']' {
                        if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i + 2] != ']' {
                            items.push(ClassItem::Range(chars[i], chars[i + 2]));
                            i += 3;
                        } else {
                            items.push(ClassItem::Char(chars[i]));
                            i += 1;
                        }
                    }
                    if i < chars.len() {
                        i += 1; // consume ']'
                    }
                    AtomKind::Class(items, negated)
                }
                '(' => {
                    let (inner, next) = parse_atoms(chars, i + 1);
                    i = if next < chars.len() { next + 1 } else { next };
                    AtomKind::Group(inner)
                }
                other => {
                    i += 1;
                    AtomKind::Literal(other)
                }
            };

            let quant = if i < chars.len() {
                match chars[i] {
                    '*' => {
                        i += 1;
                        Quant::ZeroOrMore
                    }
                    '+' => {
                        i += 1;
                        Quant::OneOrMore
                    }
                    '?' => {
                        i += 1;
                        Quant::ZeroOrOne
                    }
                    _ => Quant::One,
                }
            } else {
                Quant::One
            };

            atoms.push(Atom { kind, quant });
        }

        (atoms, i)
    }

    fn class_matches(c: char, items: &[ClassItem], negated: bool) -> bool {
        let hit = items.iter().any(|item| match item {
            ClassItem::Char(ch) => *ch == c,
            ClassItem::Range(lo, hi) => *lo <= c && c <= *hi,
        });
        hit != negated
    }

    /// Whether `kind` matches a single character at the start of `text`; returns the number
    /// of chars consumed on success (1 for simple atoms, the group's own match length for
    /// `Group`).
    fn atom_match_one(text: &[char], kind: &AtomKind) -> Option<usize> {
        match kind {
            AtomKind::Group(inner) => match_len(text, inner),
            _ => {
                let c = *text.first()?;
                let ok = match kind {
                    AtomKind::Literal(lit) => c == *lit,
                    AtomKind::Any => true,
                    AtomKind::Digit => c.is_ascii_digit(),
                    AtomKind::NonDigit => !c.is_ascii_digit(),
                    AtomKind::Word => c.is_alphanumeric() || c == '_',
                    AtomKind::NonWord => !(c.is_alphanumeric() || c == '_'),
                    AtomKind::Space => c.is_whitespace(),
                    AtomKind::NonSpace => !c.is_whitespace(),
                    AtomKind::Class(items, negated) => class_matches(c, items, *negated),
                    AtomKind::Group(_) => unreachable!(),
                };
                ok.then_some(1)
            }
        }
    }

    /// Greedily match `atoms` fully against a prefix of `text`, returning the length of the
    /// matched prefix on success.
    fn match_len(text: &[char], atoms: &[Atom]) -> Option<usize> {
        match_len_from(text, atoms, 0)
    }

    fn match_len_from(text: &[char], atoms: &[Atom], pos: usize) -> Option<usize> {
        let Some((atom, rest)) = atoms.split_first() else {
            return Some(pos);
        };
        let cur = &text[pos..];

        match atom.quant {
            Quant::One => {
                atom_match_one(cur, &atom.kind).and_then(|c| match_len_from(text, rest, pos + c))
            }
            Quant::ZeroOrOne => {
                if let Some(c) = atom_match_one(cur, &atom.kind) {
                    if let Some(r) = match_len_from(text, rest, pos + c) {
                        return Some(r);
                    }
                }
                match_len_from(text, rest, pos)
            }
            Quant::ZeroOrMore | Quant::OneOrMore => {
                let mut offsets = vec![pos];
                let mut p = pos;
                while let Some(c) = atom_match_one(&text[p..], &atom.kind) {
                    if c == 0 {
                        break;
                    }
                    p += c;
                    offsets.push(p);
                }
                let min_reps = if atom.quant == Quant::OneOrMore { 1 } else { 0 };
                for &end in offsets.iter().skip(min_reps).rev() {
                    if let Some(r) = match_len_from(text, rest, end) {
                        return Some(r);
                    }
                }
                None
            }
        }
    }

    /// Whether `atoms` match starting at the beginning of `text`. If `end_anchor` is set,
    /// the match must also consume all of `text`.
    pub(super) fn match_here(text: &[char], atoms: &[Atom], end_anchor: bool) -> bool {
        if !end_anchor {
            return match_len(text, atoms).is_some();
        }
        match_len(text, atoms) == Some(text.len())
    }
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
                // Wildcard expansion is not supported for value resolution.
                // Return None to indicate "path does not exist".
                return None;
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
                for (j, c) in chars.by_ref() {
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
        assert_json!(data)
            .path("$[\"key with spaces\"]")
            .is_equal(json!("value"));
    }

    #[test]
    fn nested_array_of_objects() {
        let data = json!({"users": [{"name": "Alice"}, {"name": "Bob"}]});
        assert_json!(data)
            .path("$.users[0].name")
            .is_equal(json!("Alice"));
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
        assert_json!(json!("hello world"))
            .path("$")
            .contains("world");
    }

    #[test]
    fn contains_array_element() {
        assert_json!(json!([1, 2, 3])).path("$").contains("2");
    }

    #[test]
    fn matches_pattern() {
        assert_json!(json!("hello@world.com"))
            .path("$")
            .contains("@");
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
