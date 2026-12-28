# Provenance

AI tools were used to write this project. Upstream source was read during development, including libmseed, libslink and SeisComP `seedlink`. This is not a clean-room implementation. Licence notices are in [NOTICE](NOTICE). The code came from the [seedcrust](https://github.com/kroniz-utab/seedcrust) repository.

Relationship is one of: **own work**, **adapted** (includes copied or translated), **interface facts only** (names, formats, layouts), **reference read** (the source was read while the code was written).

| Area | Source and version | Source licence | Relationship | Status |
| :--- | :--- | :--- | :--- | :--- |
| `crust-mseed`: `decode.rs`, `encode.rs`, `header.rs`, `source_id.rs`, `time.rs` | EarthScope libmseed 3.1.11 | Apache-2.0 | adapted (parts) | Attributed |
| `crust-mseed/src/crc32c.rs` | libmseed 3.1.11 `crc32c.c`, from Amazon aws-checksums | Apache-2.0 | adapted | Attributed |
| `crust-mseed/src/time.rs`: `gmtime64` | libmseed 3.1.11 `gmtime64.c`, from the y2038 project | MIT | adapted (translated) | Attributed |
| `crust-mseed/src/time.rs`: day of year to epoch time | Gregorian calendar rules | n/a | own work | Rewritten from a specification by an implementer without the earlier code, which followed libmseed `genutils.c` |
| `crust-slink-proto/src/utils.rs` | EarthScope libslink 4.4.0 `genutils.c` | Apache-2.0 | adapted | Attributed |
| `crust-slink-proto/src/frame.rs`: record length detection | libslink 4.4.0 `slutils.c` | Apache-2.0 | adapted (parts) | Attributed |
| `crust-slink-proto/src/state_machine.rs`: client negotiation | libslink 4.4.0 `network.c` | Apache-2.0 | adapted (parts) | Attributed |
| `crust-slink-proto/src/state_machine.rs`: server session | SeedLink protocol specification; SeisComP `seedlink` | AGPL-3.0 (SeisComP) | reference read | No adaptation recorded |
| `crust-slink-proto/src/glob.rs` | libslink 4.4.0 `globmatch.c` | public domain | adapted (translated) | Credited |
| `crust-slink-proto/src`: `command.rs`, `types.rs` | SeedLink protocol specification | n/a | interface facts only | No adaptation recorded |
| `crust-slink-proto/tests/proto_tests.rs` | libslink 4.4.0 `tests/test_globmatch.c`, `test_genutils.c` | Apache-2.0 | adapted (test values) | Attributed |
| `crust-mseed/tests/codec_tests.rs` | this project | Apache-2.0 | own work | Samples are generated; the CRC-32C value is the standard check value; one stream name also occurs in SeisComP tests |
| `seedcrust-seismic` | this project | Apache-2.0 | own work | Re-exports only |
