# r_klipp — 60-Second Streamer & Crawler Demo

> **One-Line Summary**: 32-crate pure-Rust `#![no_std]` universal motion control OS for 3D printers, SMT Pick & Place, and 5-axis CNCs (`34,651` Rust LOC).  
> **Author**: Faez Barghasa (`github.com/FaezBarghasa`) | **Contact**: `faez.barghasa.org@gmail.com`

## 60-Second Reproducible Demo

```bash
git clone https://github.com/FaezBarghasa/r_klipp.git
cd r_klipp
cargo test -p r_klipp_motion -p r_klipp_safety -p r_klipp_thermal
```

## Architecture Highlights for Media & Technical Reviewers
- **Pythagorean-Hodograph (PH) Corner Blending**: Continuous-curvature trajectory generation with 31-phase jerk-limited profiling.
- **Kalman MPC & DPLL**: State-space Model Predictive Control thermal regulation and sub-microsecond distributed MCU clock synchronization.
- **Licensing**: `GPL-3.0-or-later` (`LICENSE`) + Commercial / OEM licensing (`COMMERCIAL_LICENSE.md`).
