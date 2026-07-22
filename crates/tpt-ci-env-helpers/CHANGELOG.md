# Changelog

All notable changes to `tpt-ci-env-helpers` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `CiProvider` enum with GitHub Actions and GitLab CI detection.
- `detect_ci()` function returning the current CI provider.
- `shard_tests()` utility for deterministic test-shard splitting.
- JUnit XML writer behind the `junit` feature flag.
