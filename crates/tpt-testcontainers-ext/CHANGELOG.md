# Changelog

All notable changes to `tpt-testcontainers-ext` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-07-22

### Added

- `SurrealDb` module: image, default port (8000), health check, default credentials.
- `Qdrant` module: image, default port (6333), health check.
- Extension trait `ContainerExt` for convenient port/URL access.
