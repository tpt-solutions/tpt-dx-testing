# Changelog

All notable changes to `tpt-fixture-loader` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `load_json!` macro for loading JSON fixture files into typed structs.
- `load_yaml!` macro for loading YAML fixture files into typed structs.
- `load_sql!` macro for loading SQL fixture files as raw strings.
- Runtime `load_json_file()` / `load_yaml_file()` functions.
