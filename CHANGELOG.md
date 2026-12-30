# Changelog

All notable changes to the `chsc6x` crate are documented here. The
format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

While the crate is pre-`1.0`, breaking changes bump the **minor**
version (`0.y`), per SemVer's `0.x` rule.

## [0.1.0] - 2026-12-30

Initial release.

### Added

- **`Chsc6x`** — reads the current touch over any `embedded-hal` 1.0 I²C
  bus.
- **`Error::Incomplete`** — returned when the controller stops in the
  middle of its report, instead of a wrong position.
