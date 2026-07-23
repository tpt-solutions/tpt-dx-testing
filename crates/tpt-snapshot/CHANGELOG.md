# Changelog

All notable changes to `tpt-snapshot` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `assert_snapshot!` macro for comparing against stored snapshots.
- `should_update()` helper checking `UPDATE_SNAPSHOTS=1` env var.
- `snapshot_dir_for_file()` and `snapshot_path()` for snapshot file location.
- `read_snapshot()` and `write_snapshot()` for file I/O.
- `make_diff()` for human-readable diffs using `similar`.
- `SnapshotError` enum with `NotFound`, `Mismatch`, and `Io` variants.
