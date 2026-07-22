# Changelog

All notable changes to `tpt-snapshot-derive` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `#[derive(Snapshot)]` for structs and enums.
- `#[snapshot(skip)]` field attribute to exclude fields from snapshots.
- `#[snapshot(redact)]` field attribute to replace values with a placeholder.
- `to_snapshot_string()` method producing human-readable diffable text.
- Snapshot file read/write/update workflow via `UPDATE_SNAPSHOTS=1` env var.
