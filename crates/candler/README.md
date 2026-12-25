# candler

Candler is for people and agents who need a result about an LLM-based agent that they can defend.
You describe an experiment in one file (the models, the agent harness, the agent's configuration,
the budget and the factors that vary); Candler runs every cell of it in an isolated container,
stores each run with what produced it, grades the runs with evaluators you plug in, and reports
rates, intervals and comparisons. It drives Claude Code and OpenCode.

## Install

```sh
cargo install --locked candler
candler --help
```

`--locked` builds the dependency versions Candler is tested with, not the newest ones.

Candler builds on Linux and macOS with Rust 1.99 or later; on Windows, run it inside WSL2. On macOS
the build also needs Apple's Command Line Tools (`xcode-select --install`).

At run time, running agents needs [Docker](https://docs.docker.com/get-started/get-docker/) and an
endpoint that serves the models the experiment names. `candler resolve <experiment>` prints every
value an experiment comes to and checks that it can run.

To write your own evaluator in Python, install its helper,
[`candler-evaluator`](https://pypi.org/project/candler-evaluator/): `pip install candler-evaluator`.

## Learn more

- [The repository](https://github.com/CrackingShells/Candler): sources and issues.
- [The contract pages](https://github.com/CrackingShells/Candler/blob/main/docs/contract/index.md):
  every file format, field and refusal code.
- [The default statistics](https://github.com/CrackingShells/Candler/blob/main/docs/statistics.md):
  what each method answers and where it stops being valid.
- `candler <command> --help`.

To use Candler from a Rust program, call the operations of
[`candler_core::ops`](https://docs.rs/candler-core/latest/candler_core/ops/), the same ones the
commands call; see [`candler-core`](https://crates.io/crates/candler-core).

Candler is at `0.y.z`; expect changes.
