# seedcrust-sdk

Seismic waveform crates extracted from SeedCrust: miniSEED codec and SeedLink
protocol, plus the `seedcrust-seismic` facade.

| Crate | Description |
| :--- | :--- |
| [`crust-mseed`](crates/crust-mseed) | miniSEED v2/v3 codec, SourceId, leap-second-aware NsTime |
| [`crust-slink-proto`](crates/crust-slink-proto) | SeedLink v3.1 / FDSN SeedLink v4.0 protocol codec |
| [`seedcrust-seismic`](crates/seedcrust-seismic) | Facade re-exporting both |

## Quick start

```bash
cargo add seedcrust-seismic
```

Or individually:

```bash
cargo add crust-mseed
cargo add crust-slink-proto
```

## Development

```bash
cargo test --workspace
```

## License

Apache-2.0. See [LICENSE](LICENSE). `crust-mseed` includes material adapted from
libmseed and MIT-licensed y2038 code, and `crust-slink-proto` material adapted
from libslink; see [NOTICE](NOTICE) and [PROVENANCE.md](PROVENANCE.md).
