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
[`candler-core`](https://crates.io/crates/candler-core) and passes its driver, as an
`Arc<dyn HarnessDriver>`, to `isolation::image::DockerImageService`, `runner::plan::PlanCtx` and
`jobs::runtime::JobServices`, composing the rest of the job as the binary does; there is no shorter
entry point. The keys under a cell's `hooks` and `instructions.global` accept only the two shipped
harness names.
`isolation::assets::build_contexts` writes only the images Candler ships, so for a driver with its
own base image, set that image's directory as `base_context` of the `ImageAssets` in the `images`
field of what it returns for `"base"`, and give that to `DockerImageService`.

The reference is the [API documentation](https://docs.rs/candler-harness). The design of the traits
is in [§Harness drivers](https://github.com/CrackingShells/Candler/blob/main/__design__/architecture.md#harness-drivers).
