# Known truth by layer

**Goal**: The blocked tests' validity is guarded at the layer each fact lives in: size and power at the statistic, Simpson and an unequal-block H0 at the report. Each Bite holds, and the battery costs a small fraction of its 1271 test-seconds (high: it is the statistics' known-truth run, and its failure is silent)
**Estimate**: Sonnet, $8, cap $16. At the cap, stop, commit what is green with each kept guard seen red, and list what is left.
**Branch**: `test/test-suite-known-truth`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/test-suite HEAD` succeeds, and `test/test-suite` holds the `support_foundation` merge
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ The probe's answer is in the leaf report: the time of one binary trial through `blocking::test_blocked` against `Report::build`, and of one weighted trial, each measured in a run of that test alone. The layer split follows it, or the report says why not.
- ⬜ At the statistic layer (`test_blocked` on hand-built `Stratum` and `UnitBlock`, the call `report::tested_of` makes), the blocked binary test's rejection rate under H0 lies in the 99 % interval of 0.05 over at least 20 000 trials. The weighted test's (ties and continuous in one guard) stays within it over at least 300. Power at a stated effect clears a stated bound, not just alpha. Each is seen red under its Bite in the report: a constant p of 0.01, Fisher's p on the one-block path, a pooled table.
- ⬜ `kt_h0_binary_nominal`'s Bite names a mutation its own path takes, and is seen red under it
- ⬜ At the report layer, `kt_simpson_blocked_holds` and one unequal-block H0 guard remain, at 100–300 trials, each seen red when `analyze` pools the blocks
- ⬜ `kt_h0_one_block_nominal`, `guard_stats::t2_family_wise_error_holds_under_h0` and `t2_power_is_found` are deleted, each commit naming the guard that keeps the fact (`midp_matches_scipy_hypergeom` and `one_block_uses_midp`; `t1_holm_matches_the_second_engine`; the fisher vector); `tests/vectors/stats/power.toml` goes if nothing else reads it
- ⬜ The report checks that `report::tested_of` still calls `test_blocked`, so the statistic layer tests the path `analyze` takes
- ⬜ `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_known_truth::/) | test(/^guard_stats/) | test(/^guard_analysis_report::/)'` passes, and its slowest test in the leaf's own run is reported
- ⬜ The battery's fixtures (`Spec`, `manifest`, `view`, `record`) come from the foundation or from one shared support module with `guard_analysis_report`; none is defined twice
**References**: [R03 §Known truth](../../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — the layer table, the trial counts and half-widths; [R02 §Analysis](../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the rows; `crates/candler-core/src/analysis/report.rs::tested_of`, `analysis/blocking.rs::test_blocked`; `__design__/architecture.md` §Analysis statistics, §Known truth
**Reuses**: `analysis::splitmix::SplitMix64` and the battery's seeded `simulate`; the foundation's manifest builder; the second-engine vectors in `tests/vectors/stats/`
**Removes**: `kt_h0_one_block_nominal`; `guard_stats::t2_family_wise_error_holds_under_h0`, `t2_power_is_found`; the unused `plan.other` comparison in the weighted simulations; the fixture copies shared with `guard_analysis_report`
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: does each kept guard really go red under its Bite (apply each on a scratch copy and rerun); do the trial counts give the stated interval, and does a seed land near an edge; is the statistic layer still the path `analyze` calls; did the report layer keep the seam where blocks are assembled; is any statistical fact now guarded nowhere

Scope boundary: `guard_known_truth.rs`, the two `t2_*` of `guard_stats.rs`, `tests/vectors/stats/power.toml`, the analysis fixtures the battery shares with `guard_analysis_report` (moved, not changed). No production code. If the probe says assembly does not dominate, stop after Step 1 and report.

## Step 1: Probe the cost
**Goal**: Know where a trial's time goes before moving any guard.
**Implementation Logic**:
Load the `designing-tests` skill. Question: is the binary trial's cost in `Report::build` (assembly) or in the test? Decision: split by layer if assembly dominates; otherwise cut trials at the report layer. Time one trial of each kind in a throwaway test run alone, record the numbers in the report, then delete the throwaway.
**Deliverables**: `__reports__/test_suite_review/leaves/known_truth_layers_v0.md` (the probe's question, numbers and decision)
**Consistency Checks**: the decision is recorded in the report (expected: PASS)
**Commit**: `reports(test-suite): record where a known-truth trial spends its time`

## Step 2: The statistic layer
**Goal**: Size and power guarded at `test_blocked`.
**Implementation Logic**:
Write the statistic-layer guards over hand-built strata at the trial counts of R03, with `Guards: / Oracle: / Bite:` comments; the oracle is the planted truth and the binomial variance. See each red under each Bite, then green. Delete `kt_h0_one_block_nominal` and the two `t2_*`, each in its own commit naming the guard that keeps its fact.
**Deliverables**: `crates/candler-core/tests/it/guard_known_truth.rs` (the statistic-layer guards); `crates/candler-core/tests/it/guard_stats.rs` (the two `t2_*` gone)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_known_truth::/) | test(/^guard_stats::/)'` (expected: PASS)
**Commit**: `test(test-suite): guard the blocked tests' size at the statistic`

## Step 3: The report layer, kept small
**Goal**: Simpson and one unequal-block H0 at the report, cheaply.
**Implementation Logic**:
Cut the report-level guards to 100–300 trials and one comparison each. Share their fixtures with `guard_analysis_report` through one support module or the foundation. See each red when `analyze` pools the blocks. Report the slowest test of the filter.
**Deliverables**: `crates/candler-core/tests/it/guard_known_truth.rs` (`kt_simpson_blocked_holds`, the unequal-block H0 guard); the shared analysis fixtures
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_known_truth::/) | test(/^guard_analysis_report::/) | test(/^guard_analysis_summary::/)'` (expected: PASS)
**Commit**: `test(test-suite): keep only the report-level known-truth guards`
