//! Facade for SeedCrust seismic waveform tooling.
//!
//! ```toml
//! [dependencies]
//! seedcrust-seismic = "0.1"
//! ```
//!
//! Each crate can also be used on its own: `crust-mseed` for the miniSEED
//! codec, `crust-slink-proto` for the SeedLink protocol.

pub use crust_mseed as mseed;
pub use crust_slink_proto as slink_proto;
