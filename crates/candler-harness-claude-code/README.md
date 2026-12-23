# candler-harness-claude-code

The Claude Code harness of [Candler](https://crates.io/crates/candler). It is for a Rust program
that runs Claude Code agents, or reads their traces, through
[`candler-core`](https://crates.io/crates/candler-core). To run experiments, install
[`candler`](https://crates.io/crates/candler) instead, which includes it.

- `driver::ClaudeCodeDriver` implements `candler_harness::driver::HarnessDriver`: the command
  line, the files laid out for the agent, the session, the stop, what is collected and how a run
  ended.
- `ClaudeCodeReader` implements `candler_harness::reader::TraceReader` for Claude Code's
  stream-json output.

The supported Claude Code versions are the requirement `SUPPORTED`; Candler refuses any other.

The reference is the [API documentation](https://docs.rs/candler-harness-claude-code).
