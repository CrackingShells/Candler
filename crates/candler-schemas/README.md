# candler-schemas

The records of [Candler](https://crates.io/crates/candler), a tool that runs and grades
experiments on LLM agents, as Rust types and JSON Schema files. It is for a Rust program that reads
or writes those records: run manifests, outcome records, normalised traces, job records and events,
experiment, suite and plug-in files, and the messages of the evaluator protocol. To run
experiments, install [`candler`](https://crates.io/crates/candler) instead.

The types read and write through `serde`. The generated JSON Schema files ship with the crate, in
[`schema/`](https://github.com/CrackingShells/Candler/tree/main/crates/candler-schemas/schema),
for programs in any language.

The crate has its own release line: its version does not follow the version of `candler`.

The reference is the [API documentation](https://docs.rs/candler-schemas).
