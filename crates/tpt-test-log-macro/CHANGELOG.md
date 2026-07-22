# Changelog

All notable changes to `tpt-test-log-macro` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `#[tpt_test]` attribute macro wrapping `#[test]` and `#[tokio::test]`.
- In-memory tracing buffer that flushes only on test failure.
- Automatic subscriber installation per test.
- Support for both sync and async test functions.
