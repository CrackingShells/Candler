# candler-harness-opencode

The OpenCode harness of [Candler](https://crates.io/crates/candler). It is for a Rust program that
runs OpenCode agents, or reads their traces, through
[`candler-core`](https://crates.io/crates/candler-core). To run experiments, install
[`candler`](https://crates.io/crates/candler) instead, which includes it.

- `driver::OpenCodeDriver` implements `candler_harness::driver::HarnessDriver`: the command line,
  the configuration file, the state paths, the stop, the collect and how a run ended.
- `export::OpenCodeExportReader` reads `opencode session export`, which is the authoritative trace.
- `live::OpenCodeLiveReader` reads the NDJSON on stdout for the session id and the last word.

Both readers implement `candler_harness::reader::TraceReader`. The supported OpenCode version is
2.2.7; Candler refuses any other.

The reference is the [API documentation](https://docs.rs/candler-harness-opencode).
