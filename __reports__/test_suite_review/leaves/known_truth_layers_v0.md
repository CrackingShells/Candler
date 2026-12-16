# Leaf report: known_truth_layers (v0)

Branch `test/test-suite-known-truth`, cut from `test/test-suite` (e5bdc7c7).

## Step 1: probe

**Question.** Where does one known-truth trial spend its time: in `Report::build` (assembly of the
blocks) or in the statistic `blocking::test_blocked` that `report::tested_of` calls?
**Decision it feeds.** Assembly dominates: split by layer. Otherwise: cut trials at the report layer.

**Method.** A throwaway test in `guard_known_truth.rs`, run alone with
`cargo nextest run -p candler-core --test it -E 'test(zz_probe)'` (unoptimised `test` profile, the
profile CI runs), single thread, 200 binary and 20 weighted trials of the existing designs (two arms
over two blocks; 12 runs per cell binary, 6 weighted over 4). The `report` figures are
`Design::report` (select + `Report::build`); the `test_blocked` figures are the call alone on
hand-built `Stratum` / `UnitBlock`, with the seed `analyze` uses. The throwaway is deleted.

| Trial | Through `Report::build` | `test_blocked` alone | Share of the statistic |
|---|---|---|---|
| binary (CMH, two blocks) | 41.5 ms | 1.9 us | 0.005 % |
| weighted (permutation, 10 000 replicates, BCa) | 176.6 ms | 126.6 ms | 72 % |

**Answer.** The binary cost is entirely assembly: 20 000 trials at the statistic cost about 0.04 s
of test time, against 830 s single-thread through the report. The weighted cost is the statistic
itself (the permutation replicates and the BCa interval): moving it to the statistic layer saves
28 %, so its saving must come from the trial count (300 per scenario, the R03 figure) instead of
the layer.

**Decision.** Split by layer. Binary size and power move to `test_blocked` at 20 000 trials; the
weighted guard goes to the statistic layer at 300 trials per scenario, ties and continuous in one
guard; the report keeps Simpson and one unequal-block H0 at 100-300 trials.

## Steps 2 and 3: result

Run of the leaf's filter (`guard_known_truth`, `guard_stats*`, `guard_analysis_report`,
`guard_analysis_summary`): 57 tests, 24 s wall, all pass. Slowest: `kt_h0_unequal_blocks_nominal`
6.7 s, then `kt_h0_weighted_nominal` 5.9 s and `kt_simpson_blocked_holds` 4.5 s. The old battery
took 41 s for Simpson alone and about 7 s for each other guard of the one-block, binary and
weighted kind.

| Guard | Layer | Trials | Result | 99 % interval |
|---|---|---|---|---|
| `kt_h0_binary_nominal` | statistic | 20 000 | 996 = 0.0498 | 0.046 to 0.054 |
| `kt_power_at_0_2` | statistic | 20 000 | 0.303 (bound 0.27; normal approximation 0.30) | |
| `kt_h0_weighted_nominal`, tied | statistic | 300 | 7 = 0.023 (upper limit 0.082) | |
| `kt_h0_weighted_nominal`, continuous | statistic | 300 | 13 = 0.043 | 0.018 to 0.082 |
| `kt_simpson_blocked_holds` | report | 200 | blocked 9 = 0.045; pooled 146 = 0.73 | 0.010 to 0.090 |
| `kt_h0_unequal_blocks_nominal` | report | 100 | 3 = 0.03 | up to 0.106 |

Seed distance from the edge: six other seeds at 20 000 binary trials gave 0.0491 to 0.0503, so the
seed `0x00C0_FFEE` is not near an edge; power over two seeds gave 0.304 and 0.315, well above 0.27.

### Bites seen red (mutation applied in production code on the worktree, reverted after)

| Mutation | Red |
|---|---|
| `blocked.p = 0.01` when `blocks.len() > 1` in `blocking::binary` | `kt_h0_binary_nominal` |
| the same with `1.0` | `kt_h0_binary_nominal`, `kt_power_at_0_2` |
| `p: 0.01` in `blocking::weighted` | `kt_h0_weighted_nominal` |
| `p: 1.0` in `blocking::weighted` | `kt_h0_weighted_nominal` |
| `declared: &[]` in the `Plan` built by `analyze` (blocks pooled) | `kt_simpson_blocked_holds` (blocked rate 0.73), `kt_h0_unequal_blocks_nominal` (0.42) |

`kt_h0_binary_nominal`'s old Bite (Fisher's p on the one-block path) was a path the two-block
design never takes; the new Bite is on the multi-block path it takes. The one-block mid-p is held
by `midp_matches_scipy_hypergeom` and `one_block_uses_midp`. A pooled table is caught at the statistic layer too: the review showed that the mid-p on the
pooled table leaves the intervals of `kt_h0_binary_nominal` (0.0369) and `kt_power_at_0_2`
(0.2552), and the CMH guards catch it as well. My earlier note that the pooled test stays near
nominal under equal allocation holds only for a pooled normal approximation. The report-level pair
still holds the pooling of `analyze` itself, the assembly seam.

### The path `analyze` takes

`report::tested_of` calls `test_blocked(&Design::Weighted(..), PERMUTATION_SEED)` (report.rs:773)
and `test_blocked(&Design::Binary(..), PERMUTATION_SEED)` (report.rs:777), the call and the seed the
statistic-layer guards make. The report-level pair keeps the assembly seam.

### Shared fixtures

`candler_core::testing::analysis` holds `Spec`, `manifest`, `view`, `EVALUATOR` and `record`
(through `OutcomeRecord::builder`). The battery, `guard_analysis_report`, `guard_analysis_summary`
and candler `guard_analyze` use it; the three local copies of `Spec`/`manifest` and the two JSON
`record` copies are gone. `guard_known_truth` uses `ids::request`. Not taken, left for a later
campaign: the JSON `record` helpers of `guard_seams.rs:165`, `guard_store.rs:79`, and candler
`guard_cli.rs:42`, `guard_cli_surface.rs:365`, `guard_golden_design.rs:218`, `guard_inspect.rs:70`.

### Beyond the spec

- Deleting both `t2_*` left `rand_chacha` without a user in `candler-core`; its dev-dependency and
  the workspace entry are removed (Cargo.lock loses 20 lines).
- `gen_stats.py` loses `make_power` with `power.toml`.
- The unequal-block guard is `kt_h0_unequal_blocks_nominal`, three blocks of 24/8, 16/16, 8/24 runs
  at rates 0.8, 0.5, 0.2: pooled, the arms would pass at 0.60 and 0.40.
