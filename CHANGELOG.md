# Changelog

## 2026-12-28

No public API changes.

### crust-mseed 0.1.4

- Added: the package contains `LICENSE` and `NOTICE`, with the attributions for libmseed, y2038 (MIT) and Amazon aws-checksums that earlier versions lacked. The licence expression is now `Apache-2.0 AND MIT`.
- Fixed: the documentation no longer calls the crate a clean-room translation.
- Changed: the conversion from day of year to epoch time is a new implementation. Results of the public API are the same.

### crust-slink-proto 0.1.5

- Added: the package contains `LICENSE` and `NOTICE`, with the attribution for EarthScope libslink that earlier versions lacked.
- Changed: requires `crust-mseed` 0.1.4.

### seedcrust-seismic 0.1.4

- Added: the package contains `LICENSE` and `NOTICE`, which earlier versions lacked.
- Changed: requires `crust-mseed` 0.1.4 and `crust-slink-proto` 0.1.5.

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
