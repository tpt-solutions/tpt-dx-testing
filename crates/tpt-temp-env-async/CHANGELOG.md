# Changelog

All notable changes to `tpt-temp-env-async` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `TempEnv` guard type for safely mutating environment variables in parallel tests.
- Global `RwLock` serialization of all env mutations.
- `Drop`-based restore: restores prior value or removes var if previously unset.
- Support for both sync and `#[tokio::test]` async call sites.
- Stack semantics for nested/overlapping guards on the same key.
