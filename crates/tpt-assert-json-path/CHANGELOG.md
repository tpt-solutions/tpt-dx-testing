# Changelog

All notable changes to `tpt-assert-json-path` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `assert_json!` macro entry point with builder API.
- JSONPath evaluator supporting dot notation and bracket notation.
- Fluent assertions: `.is_equal()`, `.exists()`, `.is_none()`, `.is_string()`, `.is_number()`, `.is_object()`, `.is_array()`, `.contains()`, `.matches()`.
- Readable panic messages showing path, expected, and actual values.
