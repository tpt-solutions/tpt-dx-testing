# Changelog

All notable changes to `tpt-property-gen` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `arb_utf8()` strategy for valid UTF-8 strings including edge cases.
- `arb_bounded_int()` strategy with edge-case weighting.
- `arb_json()` strategy for valid arbitrary JSON values (depth-bounded).
