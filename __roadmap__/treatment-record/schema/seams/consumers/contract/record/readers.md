# Readers

**Goal**: The verdict (I7) and every analysis reader read the record: differing leaves must lie in the `owns` of a declared factor whose levels differ, levels come from `record.level`, and `analyze --experiment` compares `treatment_of` with the stored records, so the five factor shapes of R01 and the no-skill study analyse correctly (critical)
**Estimate**: Sonnet, $4, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/record-readers`, worktree from `feat/treatment-record` after depth 5 merged; rebased onto the campaign branch after `writers` merges
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/manifest-v2` is merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 5 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ The comparison verdict computes differing leaves with `leaves_of` on both arms' held values and accepts each only when it lies in the `owns` of a declared factor whose levels differ; the kept rules hold over `owns` (`isolation.image`, `inputs` and `environments` explained by an owned reference read by a `ref:` build entry; `census.init_tools` by an owned `tools.*` or `mcp.*` leaf); `declared_covers`, `treatment_explains`, `TREATMENT_EXPLAINED` and `tracks_treatment` are gone
- ⬜ G6 and its twin pass: a held `{a:1,b:2}` against `{a:2,b:3}` with only `a` owned is refused, and the same with only `a` differing is accepted
- ⬜ `blocking.rs::level_of` reads `record.level`; `factors_between` lists the factors whose recorded level differs; `check_factors` checks that the records of one class agree on `{factor, owns}`, else `analysis.treatment_records_disagree`; `analysis.factor_broader_than_variation` is lifted in `codes.toml`
- ⬜ `analyze --experiment` compares `file.treatment_of(cell)` with the stored records and reports a difference as `analysis.experiment_disagrees`; `varying_paths` and the record accessor from `manifest_v2` are gone
- ⬜ G1 to G5 and G7 are rewritten in the reference form and un-ignored, G10 is written here (a `run-manifest/1` store cannot be told apart on the base), and each passes for the reason its row states; `guard_golden_design` keeps its six version comparisons by model and three model comparisons by version, with the same signs
- ⬜ `cargo nextest run -p candler-core -E 'test(/analysis::|manifest::compare|guard_comparability/)'`, `cargo nextest run -p candler -E 'test(/^guard_analyze::|^guard_golden_design::/)'`, and `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` pass; `git grep -n 'red until treatment-record readers' -- crates` prints nothing
**References**: the campaign README's Context and Gotchas; `__reports__/treatment-record/leaves/guards_v0.md` (the rows and their red messages on `main`); `__reports__/treatment-record/leaves/manifest_v2_v0.md` (the accessor); R01 and R02; code: `crates/candler-core/src/manifest/compare.rs` (`declared_covers`, `treatment_explains`, `TREATMENT_EXPLAINED`, `tracks_treatment`), `crates/candler-core/src/analysis/blocking.rs` (`level_of`), `analysis/report.rs` (`factors_between`, `check_factors`, the level order), `crates/candler/src/commands/analyze.rs`, `crates/candler-schemas/src/execution.rs` (`leaves_of`, `varying_paths`, `treatment_of`, read only except the removal of `varying_paths`)
**Reuses**: `leaves_of` for differing leaves; `treatment_of` for `--experiment`; the stored `treatment` record for levels and ownership; the existing natural level order (D6: a reference orders by tag, then commit, then digest); the refusal catalogue for the new codes
**Removes**: `declared_covers`, `treatment_explains`, `TREATMENT_EXPLAINED`, and the bridge `manifest_v2` left in its place (`REFERENCE_EXPLAINED`, the `REFERENCE_ROOTS` catalogue and `reference_explains` in `compare.rs`, a prefix rule over the factor paths: the verdict restates it over `owns`, explaining locks, image and inputs only when an owned reference differs and a `ref:` build entry reads it), `compare.rs::tracks_treatment`; the path logic of `level_of`, `factors_between` and `check_factors`; `varying_paths`; the record accessor; the ignores on G1 to G5, G6's twin and G7 (corrected at the depth 6 gate: `treatment_explains`, `TREATMENT_EXPLAINED` and `tracks_treatment` were already gone at the base; `varying_paths` stays while the import calls it; the bridge's list of derived paths stays as `BUILT_FROM_REFERENCE`, behind the `owns` gate)
**Verifier**: `spec-verifier`, one pass. Attack: a reader still using a path prefix; I7 accepting an undeclared leaf; golden signs flipped; a level order that changed for an existing comparison; an ignore left on a row; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-core/src/{manifest,analysis}/**` (except `maps_one_to_one`, which `writers` moves), `crates/candler/src/commands/analyze.rs`, `crates/candler/tests/it/guard_analyze.rs`, the removal of `varying_paths` in `candler-schemas`, and `docs/contract/codes.toml`.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read the verdict, the analysis readers and `analyze --experiment` through colgrep, and the guards report. Write an architecture report sized to this leaf covering:
- the verdict over `owns`, with a diagram of what each reader reads from the record;
- how each kept rule is restated;
- how `--experiment` compares;
- the level order for references;
- what it reuses, what it deletes, and the alternatives it rejected.

Send it to the coordinator and wait for the go; the coordinator reads it against `writers`' report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/readers_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(analysis): read the treatment record`

## Step 2: The verdict over owns
**Goal**: I7 is decided by ownership, not by path prefixes.
**Implementation Logic**:
Load the `designing-tests` skill. Un-ignore G6's twin and see it red. Compute differing leaves with `leaves_of`; accept each only inside an owned footprint whose levels differ; restate the kept rules over `owns`. Delete the prefix machinery.
**Deliverables**: `manifest/compare.rs`; G6 and its twin green (in `crates/candler-core/tests/it/guard_comparability.rs`)
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/manifest::compare|guard_comparability/)'` (expected: PASS)
**Commit**: `feat(manifest): judge a comparison by what each factor owns`

## Step 3: The analysis readers and --experiment
**Goal**: Every analysis reader and `--experiment` read the record.
**Implementation Logic**:
Rewrite G1 to G5 and G7 in the reference form and remove their ignores; write G10; see each red before the reader it guards moves. Move `level_of`, `factors_between` and `check_factors` onto the record, and add `analysis.treatment_records_disagree`. Compare `treatment_of` with the stored records in `analyze --experiment`. Delete `varying_paths` and the accessor. Lift `analysis.factor_broader_than_variation`.
**Deliverables**: `analysis/blocking.rs`, `analysis/report.rs`, `commands/analyze.rs`; the code rows; the rows un-ignored
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/analysis::/)'` and `cargo nextest run -p candler -E 'test(/^guard_analyze::|^guard_golden_design::/)'` (expected: PASS)
**Commit**: `feat(analysis): read levels and ownership from the treatment record`

## Step 4: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test other than C1 and C2 (integration deletes those), unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: each row red then green with its message, the golden numbers before and after, what was reused and deleted, any helper added with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/readers_v0.md`
**Consistency Checks**: `cargo clippy -p candler-core -p candler --all-targets -- -D warnings`, `cargo check --workspace`, and `git grep -n 'red until treatment-record readers' -- crates` prints nothing (expected: PASS)
**Commit**: `reports(analysis): close the record readers`
