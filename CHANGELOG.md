# Changelog

Versions ending in `-b` are beta pre-releases. Cargo selects them only when
they are requested explicitly, for example `crust-mseed = "0.1.3-b"`.

## Unreleased

### crust-mseed 0.1.3-b

- Fixed: the crate now builds on Rust 1.85, its declared minimum version.
  0.1.2 used standard library functions that need Rust 1.87 and 1.88.

### crust-slink-proto 0.1.4-b

- Fixed: the crate now builds on Rust 1.85, its declared minimum version.
  0.1.3 used `let` chains, which need Rust 1.88.
- Changed: requires `crust-mseed` 0.1.3-b.

### seedcrust-seismic 0.1.3-b

- Changed: requires `crust-mseed` 0.1.3-b and `crust-slink-proto` 0.1.4-b, so
  the facade also builds on Rust 1.85.

No public API or behaviour changes in any of the three crates.
