# candler-harness

The interface between [Candler](https://crates.io/crates/candler) and an agent harness. It is for
the author of a driver for an agent that Candler does not drive yet. To run experiments, install
[`candler`](https://crates.io/crates/candler) instead.

A driver implements `driver::HarnessDriver`: it says how to prepare, launch, observe, stop and
collect its harness. A `reader::TraceReader` turns the harness's raw output into normalised
sessions and events, and a harness that runs as a session also has a `spec::SessionTracker`, which
follows its turns and pending work. All of them work on data: a driver never spawns, signals or
opens a socket, and Candler runs every command and HTTP call a driver describes.

The crate also holds the data types the traits exchange, the readers of a cell's instruction texts,
hooks and MCP servers, and the refusal codes of its errors.

The `candler` binary runs only the drivers it is built with,
[Claude Code](https://crates.io/crates/candler-harness-claude-code) and
[OpenCode](https://crates.io/crates/candler-harness-opencode). To run another, a Rust program uses
[`candler-core`](https://crates.io/crates/candler-core): it passes its drivers, each as an
`Arc<dyn HarnessDriver>`, to `runner::harnesses::Harnesses::new`, builds an `ops::context::Context`
with them, and calls the operations of `ops`, as the binary does. A job runs in a process of its
own, so the executable the context names must answer `supervise --job <id>` with
`ops::supervise::supervise` and the same drivers. The keys under a cell's `hooks` and
`instructions.global` accept only the two shipped harness names.

A driver's `base_image` must name a build context that `candler-core` ships, a directory of its
`assets/docker`; any other name is refused when a job is resolved or run. A harness that needs a
base image of its own has to have it added there.

The reference is the [API documentation](https://docs.rs/candler-harness). The design of the traits
is in [§Harness drivers](https://github.com/CrackingShells/Candler/blob/main/__design__/architecture.md#harness-drivers).
