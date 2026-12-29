<div align="center">

<h1><img src="waveform.svg" alt="SeedCrust SDK" width="100%"></h1>

**Read and write miniSEED v2/v3 records and implement SeedLink v3.1/v4.0 sessions in Rust.**

[![crates.io](https://img.shields.io/crates/v/seedcrust-seismic?style=flat-square)](https://crates.io/crates/seedcrust-seismic) · [API reference](https://docs.rs/seedcrust-seismic)

**[Quick start](#quick-start)** · **[Crates](#crates)** · **[Development](#development)**

</div>

## Quick start

A file reader only needs `crust-mseed`. A live client can use `seedcrust_seismic::slink_proto` for the session and `seedcrust_seismic::mseed` for each waveform record. To run a server, see [SeedCrust](https://github.com/kroniz-utab/seedcrust).

Add the combined crate to your Cargo project.

```bash
cargo add seedcrust-seismic
```

To use the crates independently, choose the dependency you need.

```bash
cargo add crust-mseed
cargo add crust-slink-proto
```

## Crates

| Crate | Description |
| :--- | :--- |
| [`crust-mseed`](crates/crust-mseed) | miniSEED v2/v3 codec, SourceId, leap-second-aware NsTime |
| [`crust-slink-proto`](crates/crust-slink-proto) | SeedLink v3.1 / FDSN SeedLink v4.0 protocol codec |
| [`seedcrust-seismic`](crates/seedcrust-seismic) | Facade re-exporting both |

## Development

```bash
cargo test --workspace
```

## License

Apache-2.0. See [LICENSE](LICENSE). `crust-mseed` includes material adapted from
libmseed and MIT-licensed y2038 code, and `crust-slink-proto` material adapted
from libslink. See [NOTICE](NOTICE) and [PROVENANCE.md](PROVENANCE.md).
