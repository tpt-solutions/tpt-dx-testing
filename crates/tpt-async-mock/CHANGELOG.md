# Changelog

All notable changes to `tpt-async-mock` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `#[automock]` attribute macro for generating mock structs from trait definitions.
- Correct `Send` bounds without requiring manual `BoxFuture` wrappers.
- Support for trait methods with lifetimes, generics, and default methods.
- Expectation API: `.expect_method().returning(...).times(N)`.
- Call recording and verification (on drop or explicit `.verify()`).
