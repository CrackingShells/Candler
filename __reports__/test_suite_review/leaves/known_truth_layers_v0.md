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
