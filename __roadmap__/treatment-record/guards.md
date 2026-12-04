# Guards

**Goal**: The reader rows G1 to G7 and the controls C1 and C2 exist through the binary, written in `main`'s syntax and seen red (or green, for the controls) for the reason the plan states, so each later leaf has a target that already failed (critical)
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, commit the rows that are red for their stated reason, and list the rest in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `test/treatment-guards`, worktree from `feat/treatment-record`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ G1, G2, G3, G4, G5 and G7 are end-to-end rows in `crates/candler/tests/it/guard_analyze.rs` through `tests/it/support/cli_run.rs::World`, each red on `df2fbd27` with the failure the plan's guard table names (G1 `experiment_disagrees`, G2 `factor_broader_than_variation`, G3 `pairs_not_one_factor=1`, G4 a refusal, G5 `not_one_factor`, G7 `MissingField{treatment}`), and each committed `#[ignore = "red until treatment-record readers"]`; the leaf report quotes each message
- ⬜ G6 is a unit row in the `#[cfg(test)]` module of `crates/candler-core/src/manifest/compare.rs`: held `{a:1,b:2}` against `{a:2,b:3}` with only `a` declared is refused (green on the base, red under the bite "accept any leaf below a declared path"), and its twin (only `a` differs) is accepted (red on the base, ignored as above)
- ⬜ C1 (an `instructions.global` factor with inline values) and C2 (a `model.id` factor) are `confirm_` rows, green on the base
- ⬜ Each row carries a `Guards: / Oracle: / Bite:` doc comment, stubs `--set model.endpoint`, and rewrites each run's `integrity` to `{"kind":"valid"}` (outside the digest); each takes about 7 to 12 s
- ⬜ `cargo nextest run -p candler --run-ignored only -E 'test(/^guard_analyze::/)'` lists the six ignored rows as failed with their stated messages, and `cargo nextest run -p candler -E 'test(/^guard_analyze::/)'` passes
- ⬜ `cargo clippy -p candler -p candler-core --all-targets -- -D warnings` passes
**References**: the plan's guard table, restated in the campaign README's Success Gates; [R01](../../__reports__/analysis-factors/00-findings_probe_factor_shapes_v0.md) — the five probed shapes and their messages; the test `f1_a_declared_factor_is_analysed_by_its_levels` on the local branch `analysis-factors/one-factor-concept` — a run shape to copy (read with `git show`, never merged)
**Reuses**: `World` and its helpers in `crates/candler/tests/it/support/cli_run.rs` (including the git skill fixture and `World::move_tag`); the existing rows of `guard_analyze.rs`; the `ArmView` constructors already used by `compare.rs` tests
**Removes**: nothing
**Verifier**: none; merged on the implementer's report (the base messages are its evidence), and the coordinator reruns one row to see its message

Scope boundary: test code only, in the two files named. No production code changes. R1, R2 and G10 cannot be written on the base and belong to `planner_cli`, `reference_resolver` and `readers`.

## Step 1: Architecture report and the coordinator's go
**Goal**: The row designs and the helpers they share are agreed before any test is written.
**Implementation Logic**:
Load the `designing-tests` skill. Read `World`, the existing `guard_analyze.rs` rows and the probe report, through colgrep. Write a short architecture report covering four points:
- for each row, the experiment it writes, the verbs it runs, its oracle and its bite;
- which existing `World` helpers each row reuses;
- the one helper, if any, that the rows would share;
- why no row duplicates an existing guard.

Send the report to the coordinator and wait for the go.
**Deliverables**: `__reports__/treatment-record/leaves/guards_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(analysis): design the treatment record guard rows`

## Step 2: End-to-end rows and controls
**Goal**: G1 to G5, G7, C1 and C2 run through the binary and fail or pass as the plan states.
**Implementation Logic**:
Write the rows in `guard_analyze.rs` in `main`'s syntax. G1 is a `[treatment]` factor over two tags of one skill, analysed with `--experiment`. G2 is `model` with levels `{id, effort}`, through both `analyze` and `analyze --experiment`. G3 is `prompt.values.a` under a held table. G4 is a fixed `model.effort` with a factor `model {id}`. G5 is two factors, `model {id}` and `model.endpoint`. G7 is two `instructions.global` texts and no skill. C1 and C2 are the controls. Run them on the base and record each message. Then mark the six red rows ignored, with the reason string the README fixes.
**Deliverables**: `crates/candler/tests/it/guard_analyze.rs` (G1–G5, G7, `confirm_` C1 and C2)
**Consistency Checks**: `cargo nextest run -p candler --run-ignored only -E 'test(/^guard_analyze::/)'` (expected: FAIL)
**Commit**: `test(analysis): show the factor shapes the path record breaks`

## Step 3: The I7 unit row and the report
**Goal**: G6 holds the undeclared-key refusal and shows its twin red.
**Implementation Logic**:
In the `compare.rs` test module, build the two arms with the existing constructors. The refusal row passes on the base; check its bite on a scratch edit and record the message. The twin is ignored with the README's reason. Write the leaf report: every row, its base message, its bite, and how long it takes.
**Deliverables**: `crates/candler-core/src/manifest/compare.rs` (test module: G6 and its twin); `__reports__/treatment-record/leaves/guards_v0.md`
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/manifest::compare/)'` and `cargo nextest run -p candler -E 'test(/^guard_analyze::/)'` (expected: PASS)
**Commit**: `test(analysis): state that an undeclared leaf below a factor is refused`
