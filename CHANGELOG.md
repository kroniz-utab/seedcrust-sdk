# Changelog

## Unreleased

### crust-mseed

- Changed: the conversion from day of year to epoch time is a new implementation. Results are the same, and dates at the very edge of the `i64` range are now exact instead of refused.

## 2026-12-27

No public API or behaviour changes in any of the three crates.

### crust-mseed 0.1.3

- Fixed: the crate now builds on Rust 1.85, its declared minimum version.
  0.1.2 used standard library functions that need Rust 1.87 and 1.88.

### crust-slink-proto 0.1.4

- Fixed: the crate now builds on Rust 1.85, its declared minimum version.
  0.1.3 used `let` chains, which need Rust 1.88.
- Changed: requires `crust-mseed` 0.1.3.

### seedcrust-seismic 0.1.3

- Changed: requires `crust-mseed` 0.1.3 and `crust-slink-proto` 0.1.4, so the
  facade also builds on Rust 1.85.
