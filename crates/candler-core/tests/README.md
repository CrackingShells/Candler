# candler-core tests

## Dev-dependencies

`candler-harness-claude-code` and `candler-harness-opencode` are dev-dependencies of this crate and
reach the tests only.

## Guard files

Each file under `it/` pins one module or seam. They are modules of the one `it` binary.

| File | Pins |
|---|---|
| `guard_resolve.rs` | configuration loading, layering and preflight |
| `guard_resolve_surface.rs` | the split of the budget |
| `guard_secrets_step.rs` | one check per declared secret, never a value |
| `guard_settings_out_of_cell.rs` | a setting an experiment file writes reaches the resolver and never the cell |
| `guard_upstream_ca.rs` | the `gateway.upstream_ca` machine setting |
| `guard_agent_config.rs` | instruction texts and hooks of a cell: they vary the digest, misuses are refused |
| `guard_ref_context.rs`, `guard_reference_pin.rs` | the `ref:` build context and the `reference_pin@1` step |
| `guard_silent_acceptance.rs` | input once accepted and ignored is refused with a code and a pointer |
| `guard_signal.rs` | the source scan for shared control markers; it never spawns a process (the signal guard is `src/supervise/signal/tests.rs`, the `/proc` reader is `src/supervise/platform/tests.rs`) |
| `guard_detach.rs` | the launcher's wait for a detached supervisor |
| `guard_build_contexts.rs` | the build contexts handed out below a store root: every file the crate holds under `assets/docker`, and the refusal of a name it does not embed |
| `guard_spec_file.rs` | the spec file the evaluate supervisor keeps in the job directory; it re-runs the test binary as a child |
| `guard_frames.rs` | the framing property and the literal frame cases |
| `guard_store.rs` | what a stopped writer leaves, append-only files, the frozen layout |
| `guard_transcript.rs` | the rendered transcript of a stored trace |
| `guard_seams.rs` | one run from spawn to its stored outcomes through a fake harness; it spawns |
| `guard_import_mini.rs` | the import into a store, over the mini-corpus |
| `guard_golden.rs` | the import of the 240-run golden corpus; both tests are `#[ignore]` |
| `guard_analysis_report.rs`, `guard_analysis_summary.rs` | the `analyze` report, and the decision summary and spend derived from it |
| `guard_stats.rs`, `guard_stats_blocking.rs` | the rate algebra of the tally, and the choice of blocks and tests |
| `guard_test_templates.rs` | the test-support templates kept on disk |
| `guard_assert_clean.rs` | the scan helper the scan guards share |

The guards of the process supervisor, the legacy mapping, the job runtime and orchestration, the
run steps (plan, exec, session, evidence) and the docker isolation are lib unit tests beside the
code: `supervise::tests::guard_supervise`, `import::tests::mapping`, `jobs::runtime::tests`,
`jobs::orchestrate::tests`, `runner::{plan,exec}::tests`, `isolation::{container,image,gateway}::tests`
and `manifest::compare::tests`. The oracle of the legacy import is `src/test_support/legacy/`.

`it/support/` holds the shared helpers, `oracle/` the oracle scripts and its vectors, and
`fixtures/` the data ([fixtures/README.md](fixtures/README.md)).

## Running the guards

```sh
cargo nextest run -p candler-core
```

The golden guards read the corpus named by `CANDLER_GOLDEN_CORPUS` and write their report to
`CANDLER_GOLDEN_REPORT`:

```sh
CANDLER_GOLDEN_CORPUS=<corpus> CANDLER_GOLDEN_REPORT=<file> \
  cargo nextest run -p candler-core --run-ignored only -E 'test(/^guard_golden::/)'
```

`guard_seams` and `guard_spec_file` of the `it` binary spawn processes, as does
`supervise::tests::guard_supervise` of the lib. Run the `supervise::signal` tests of the lib binary first and only spawn when they
pass against unmodified `src/`.
