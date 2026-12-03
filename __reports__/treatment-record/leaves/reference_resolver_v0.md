# reference_resolver: leaf report (v0)

**Branch**: `feat/reference-resolver` · **Commits**: `6f31bf81` (code, steps 2 and 3), `4e5a22b7` (`docs(api)`), this report.

## Gates

| Gate | Evidence |
|:--|:--|
| 1 pin, no source in the hash | `guard_reference_pin::a_reference_becomes_its_pin_and_two_sources_give_one_cell`: two checkouts of one commit, one `comparable` digest, the two `sources[]` entries differ in `from`; `a_directory_as_it_stands_and_a_set_value_are_pinned`: no tag or commit gives a digest and no commit, for a directory, a file and a `--set` value |
| 2 location rule | `relative_to` rewrites `source` at every `takes_reference` path and leaves a URL as written; the `request.treatment` case is one call into `legacy::holds_source` |
| 3 shim | `guard_treatment_source`, `guard_resolve`, `guard_treatment_context` unchanged and green; the shim is `resolve/legacy.rs` plus `TreatmentIdentityStep` (it needs `SkillTree`), both naming `manifest_v2` as their deleter |
| 4 `ref:` | `guard_treatment_context::a_ref_context_is_the_pinned_references_tree` (new test beside the old ones); `config.reference_absent` in `a_url_source_and_an_absent_reference_are_refused`. Fragment entries use the same `entry_path`; the existing plug-in guards stay green |
| 5 ground truth | `ground_truth_in_a_referenced_file_is_refused` (a file reference), and the `ref:` context test (a tree) |
| 6 R2 | `a_url_source_and_an_absent_reference_are_refused`; red under the bite "join a URL under the experiment's directory" (tests 1 to 3 went red together with the next bite), green after |
| scoped suite, clippy, workspace check, contract pages | 91 tests pass (`resolve::`, `guard_resolve`, `guard_image`, `guard_ground_truth`, `guard_plugin_environment`, `guard_treatment_`, `guard_reference_pin`, `guard_refusal_codes`, `guard_agent_config`, `guard_session`, `guard_declared`, `guard_settings_out`, `guard_egress`); the `candler` contract and driver-answer guards pass after blessing; `cargo clippy -p candler-core --all-targets -- -D warnings` and `cargo check --workspace` are clean |

Bites seen red: the pin losing to the file layer (derived pin moved below the file layer) turned the `--set` and written-reference tests and the digest test red; a URL treated as a path turned R2 red. Both restored.

## Check for depth 3 siblings

No step before `reference_pin@1` reads a value at a path that takes a reference. The only step before it is `plugin_environment@1`, which reads `isolation.build.plugin`, the fragment's own files, and writes the `isolation.build.*` values and egress; it never reads `skills.*`, `instructions.*` or any other reference path. After `reference_pin@1` the cell holds the pin at those paths, never the raw table: `Layered::resolve` ranks a derived value above the file, project, user and explicit layers at a `takes_reference` path.

## What it reuses and what it adds

- Reused: `tree_at`, `show_file`, `resolve_commit` (moved to `resolve/reference.rs`, one `MARKER`), `run_git`, `Walk` and the file digest of `tree.rs` (`BuildContext::of` now calls the shared `file_digests`; `tree_digest` is the same JSON minus the Dockerfile), `walk_files` of the ground truth, `takes_reference`, `RefEntry`, `ReferencePin::new`, `derive_from`, the step registry and `step_refusal`.
- Added with a reason: `kind_at` (`git cat-file -t`: a path may be a file or a directory and `show_file` and `tree_at` each fail on the other); `PinStore` (one pin and extraction per distinct reference, found again by its pin); `PinError::NotLocal` (the one refusal that is a check, not an error); `legacy::reference_at` (builds a `Reference` from its wire form, since `Reference` is non-exhaustive and has no constructor).
- Removed: `skill_tree_refusal`, `checkout_of`, `treatment_exposures`, the git calls of the old identity step, the `NO_PATH` entry for skills (the array is empty).

## Decisions that differ from, or add to, the architecture report

- The store is made in `register_m2b_steps`, not carried by `M2bServices`, so the CLI crate's `compose_resolver` does not change. One registered resolver is one store; the planner (depth 4) must resolve its cells through one resolver, or build the steps itself with `with_pins`.
- `reference_pin@1` joins a relative `source` to `config.cwd`: a `--set` reference is not rewritten by `relative_to` (the CLI does that for `request.treatment` only). Planner_cli may keep that, or absolutise at the CLI.
- A treatment with neither tag nor commit pins nothing, as before, so existing resolutions are unchanged.
- The ground truth keeps a fallback for a treatment whose `treatment` root carries a commit and no pin at `skills.<name>` (the existing guard derives it with a fake step); it is the shim's, with the same deleter.
- Steps 2 and 3 are one commit: the pin store, the image reader and the ground-truth reader were one compile unit once `tree_at` moved.

## Not covered

- Reference tables in plug-in fragments at `skills.*`: out of scope as ruled; only `ref:` entries in fragments read a reference.
- The CLI's `request_settings` and `input_for_level` still carry `request.treatment` (planner_cli).
- No end-to-end guard of a `ref:` requirements entry; it shares `entry_path` with the context, which is tested.
- `reference_not_laid_out` belongs to planner_cli.

## Findings

- `Reference` has no constructor and is non-exhaustive, so code outside `candler-schemas` builds one only by deserialising it. A `Reference::new` in schemas would remove `legacy::reference_at`; left as it is because schemas are out of this scope.
- The spec named `resolve/preflight.rs` for the shim and for the old special cases; none was there (see the architecture report).
