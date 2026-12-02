# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Complete `GPL-3.0` `LICENSE` and `COMMERCIAL_LICENSE.md` for OEM/commercial licensing.

### Fixed
- Added `Default` implementation for `DmaStepEngine` in `mcu-drivers`.
- Resolved `large_enum_variant` Clippy lint on `HostCommand` in `r_klipp_api`.

## [1.0.0] - 2026-09-08

### Added
- 32-crate pure Rust `no_std` motion control OS with Pythagorean-Hodograph corner blending, Kalman MPC, and DPLL clock sync.
