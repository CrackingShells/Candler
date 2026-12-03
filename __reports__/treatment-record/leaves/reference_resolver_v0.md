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

- The store is carried by `M2bServices.pins` (changed in review fix 8; first it was made in `register_m2b_steps`). One `services` is one plan's store.
- `reference_pin@1` joins a relative `source` to `config.cwd` (now lexically, through `reference::absolute`, which the shim also uses; see Review fixes): a `--set` reference is not rewritten by `relative_to` (the CLI does that for `request.treatment` only). Planner_cli may keep that, or absolutise at the CLI.
- A treatment with neither tag nor commit pins nothing, as before, so existing resolutions are unchanged.
- The ground truth keeps a fallback for a treatment whose `treatment` root carries a commit and no pin at `skills.<name>` (the existing guard derives it with a fake step); it is the shim's, with the same deleter.
- Steps 2 and 3 are one commit: the pin store, the image reader and the ground-truth reader were one compile unit once `tree_at` moved.

## Not covered

- Reference tables in plug-in fragments at `skills.*`: out of scope as ruled; only `ref:` entries in fragments read a reference.
- scp-style `git@host:path` sources: not recognised as URLs, so they are read as a path and refused as a missing directory.
- The CLI's `request_settings` and `input_for_level` still carry `request.treatment` (planner_cli).
- No end-to-end guard of a `ref:` requirements entry; it shares `entry_path` with the context, which is tested.
- `reference_not_laid_out` belongs to planner_cli.

## Findings

- `Reference` has no constructor and is non-exhaustive, so code outside `candler-schemas` builds one only by deserialising it. A `Reference::new` in schemas would remove `legacy::reference_at`; left as it is because schemas are out of this scope.
- The spec named `resolve/preflight.rs` for the shim and for the old special cases; none was there (see the architecture report).

## Review fixes

Head after the fixes is the commit that follows this section; no rebase was made.

| # | Fix | Where |
|:--|:--|:--|
| 1 | `is_url` follows RFC 3986 (letter, then letters, digits, `+-.`, then `://`); a unit table covers `git+ssh://`, `git+https://`, `s3://b`, `https://`, `./a`, `../a`, `C:/x`, `/abs`, a name with a colon, `git@host:x`, `1http://` | `reference.rs::tests` |
| 2 | Refusals say what to do: "set a reference table at `<path>`", "clone it and give its local directory as `source`" (codes and pages unchanged, so no `docs(api)` commit) | `reference_pin.rs`, `reference.rs` |
| 3 | The go and its rulings are recorded | architecture report § Go |
| 4 | `entries()` reads the build entries as the image step does (`fragment_of`, `requirement_entries`), so a plug-in's own `ref:` entry is checked; test `a_plugins_ref_entry_with_no_reference_is_refused` covers a requirement and a context | `reference_pin.rs`, `image.rs`, `guard_plugin_environment.rs` |
| 5 | `Pinned::file_at` and `dir_at` read a `ref:` entry: a directory, a link, a file over the 1 MiB cap, a path leaving the extraction and a subpath into a single-file reference are each refused with a clear message; test `a_ref_requirement_is_a_bounded_regular_file` (also the absent reference) | `reference.rs`, `image.rs` |
| 6 | Ground truth fails closed: a table at a reference path that is not a held pin is a failed check, never skipped; a file reference is shown by its own path; the dead arm is gone; `.git` is skipped as the digest skips it; the test asserts the whole place text | `ground_truth.rs`, `guard_reference_pin.rs` |
| 7 | `digest_of` walks with `BuildContext::walk().screen(skip_git)` | `reference.rs` |
| 8 | `ImageIdStep::new`, `GroundTruthStep::new` and `TreatmentIdentityStep::new` take an `Arc<PinStore>`; `with_pins` and the private stores are gone; `M2bServices` gains `pins` (and the two CLI sites that build it or the ground-truth step are updated: `crates/candler/src/commands/preflight.rs`, outside the leaf's scope, two lines) | steps, tests |
| 9 | `reference::absolute(cwd, source)` joins and normalises with the `lexical` helper of the location rule; `reference_pin@1` and the shim both call it; its doc names `planner_cli` as its deleter; test `the_set_route_and_the_file_route_give_one_pin` | `reference.rs`, `legacy.rs` |
| 10 | Production route test `ground_truth_reads_the_pin_the_identity_step_made`: the identity step pins `skills.demo`, the ground truth reads it from the shared store and names it | `guard_reference_pin.rs` |

11. Fix 6 had a side effect: a refused reference left its raw table in the cell, so the ground truth refused it too and the user got `resolve.preflight_failed` with two causes. `reference_pin@1` is now a gate (the resolver's own mechanism for a step whose failure ends the resolution), so a refused reference gives its one code, `config.reference_source_not_local` or `config.reference_absent`. The R2 test now runs both through `register_m2b_steps` as well as the pin step alone, and is red without the gate. The hand-composed fail-closed case (no pin step ran) stays refused.

Results: 96 scoped tests pass; `cargo clippy -p candler-core --all-targets -- -D warnings`, `cargo check --workspace --tests` and `contract_pages::` (with `guard_driver_answers`) are clean.
