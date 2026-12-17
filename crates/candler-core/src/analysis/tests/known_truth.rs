//! The blocked tests on simulated experiments of known truth hold their nominal error rate, each
//! fact at the layer it lives in.
//!
//! The statistic layer calls `blocking::test_blocked` on hand-built blocks, the call
//! `report::tested_of` makes, so its trials are cheap and number in the tens of thousands: it holds
//! the size and the power of the tests. The report layer runs `Report::build` over fabricated runs,
//! where assembling the blocks costs most of a trial, so it keeps a few hundred trials and the
//! facts that only assembly can break: the blocks are not pooled. Both draw from a seeded
//! `SplitMix64`.

use crate::test_support::analysis_fixtures::{self as analysis, EVALUATOR, Spec, view};
use crate::test_support::digest::request;
use candler_core::analysis::blocking::{Design as BlockedDesign, Stratum, test_blocked};
use candler_core::analysis::permutation::UnitBlock;
use candler_core::analysis::report::{
    Comparison, Entry, PERMUTATION_SEED, Report, ReportInput, RunView, Tested,
};
use candler_core::analysis::splitmix::SplitMix64;
use candler_core::evaluation::selection::select::select;
use candler_schemas::outcome::OutcomeRecord;
use candler_schemas::primitives::{FieldPath, NameVersion};
use serde_json::json;

const ALPHA: f64 = 0.05;
/// The two-sided 99 % normal quantile.
const Z99: f64 = 2.575_829_303_549;

// ---- the statistic ---------------------------------------------------------------

/// A uniform draw on `[0, 1)`.
fn uniform(rng: &mut SplitMix64) -> f64 {
    let high = u32::try_from(rng.next_u64() >> 32).unwrap_or(0);
    f64::from(high) / 4_294_967_296.0
}

/// Binomial draws of `trials` at rate `p`.
fn binomial(rng: &mut SplitMix64, trials: u32, p: f64) -> usize {
    (0..trials).filter(|_| uniform(rng) < p).count()
}

/// The rejection rate and the half-width of its 99 % interval around the rate itself.
fn rate_of(rejections: u32, trials: u32) -> (f64, f64) {
    let rate = f64::from(rejections) / f64::from(trials);
    (rate, Z99 * (rate * (1.0 - rate) / f64::from(trials)).sqrt())
}

/// Whether `value` lies in the 99 % interval of the rejection rate, the normal one around `value`
/// with its own variance, so the check does not widen with a rate that strays.
fn holds(rejections: u32, trials: u32, value: f64) -> bool {
    let rate = f64::from(rejections) / f64::from(trials);
    (rate - value).abs() <= Z99 * (value * (1.0 - value) / f64::from(trials)).sqrt()
}

/// Whether the rejection rate stays at or below the upper limit of the 99 % interval of `value`,
/// the bound a conservative test must keep.
fn within_upper(rejections: u32, trials: u32, value: f64) -> bool {
    let rate = f64::from(rejections) / f64::from(trials);
    rate - value <= Z99 * (value * (1.0 - value) / f64::from(trials)).sqrt()
}

/// Workers a simulation spreads its experiments over.
const WORKERS: u64 = 4;

/// Runs `trials` experiments over `WORKERS` threads, each with its own stream of `seed`, and sums
/// the two counts `experiment` returns.
fn simulate<F>(trials: u32, seed: u64, experiment: F) -> (u32, u32)
where
    F: Fn(&mut SplitMix64) -> (u32, u32) + Sync,
{
    let share = trials / u32::try_from(WORKERS).expect("small");
    std::thread::scope(|scope| {
        let workers: Vec<_> = (1..=WORKERS)
            .map(|w| {
                let run = &experiment;
                scope.spawn(move || {
                    let mut rng = SplitMix64::new(seed ^ w.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                    (0..share).fold((0, 0), |held, _| {
                        let (x, y) = run(&mut rng);
                        (held.0 + x, held.1 + y)
                    })
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("a worker"))
            .fold((0, 0), |held, (x, y)| (held.0 + x, held.1 + y))
    })
}

/// One block of a binary experiment at the statistic: the runs and the pass rate of each arm.
struct Block {
    runs: (u32, u32),
    rates: (f64, f64),
}

/// The passes of `runs` runs at rate `p`.
fn passes(rng: &mut SplitMix64, runs: u32, p: f64) -> u64 {
    u64::try_from(binomial(rng, runs, p)).unwrap_or(0)
}

/// The rejection count of `trials` binary experiments over `blocks`, each drawn as the passes of
/// the two arms of every block and tested by `test_blocked`, the call `analyze` makes.
fn rejections_at_statistic(blocks: &[Block], trials: u32, seed: u64) -> u32 {
    let level: FieldPath = "plan.other".parse().expect("a field path");
    simulate(trials, seed, |rng| {
        let strata: Vec<Stratum> = blocks
            .iter()
            .enumerate()
            .map(|(at, block)| Stratum {
                key: vec![(level.clone(), json!(at))], // BORROW: the stratum owns its key
                a: (
                    passes(rng, block.runs.0, block.rates.0),
                    u64::from(block.runs.0),
                ),
                b: (
                    passes(rng, block.runs.1, block.rates.1),
                    u64::from(block.runs.1),
                ),
            })
            .collect();
        let blocked =
            test_blocked(&BlockedDesign::Binary(&strata), PERMUTATION_SEED).expect("a test");
        (u32::from(blocked.p < ALPHA), 0)
    })
    .0
}

/// Guards: the false-positive rate of the blocked binary test under H0, at the statistic. Both
/// arms pass at 0.3 in block x and 0.6 in block y (equal within blocks, unequal between them), 12
/// runs per cell; the rejection rate of 20 000 experiments lies in the 99 % binomial interval of
/// 0.05 (half-width 0.004).
/// Oracle: the planted truth (no difference within any block) and the binomial variance of a rate
/// of 0.05 over 20 000 trials.
/// Bite: a constant p of 0.01 from the multi-block path leaves the interval.
#[test]
fn kt_h0_binary_nominal() {
    const TRIALS: u32 = 20_000;
    let blocks = [(0.3, 0.3), (0.6, 0.6)].map(|rates| Block {
        runs: (12, 12),
        rates,
    });
    let rejected = rejections_at_statistic(&blocks, TRIALS, 0x00C0_FFEE);
    let (rate, half) = rate_of(rejected, TRIALS);
    println!("kt_h0_binary_nominal: {rejected}/{TRIALS} = {rate:.4} (+-{half:.4})");
    assert!(
        holds(rejected, TRIALS, ALPHA),
        "rejection rate {rate:.4} outside the 99 % interval of 0.05"
    );
}

/// Guards: the power of the blocked binary test at a difference of 0.2 (B minus A in every
/// block: 0.3 to 0.5 in block x, 0.5 to 0.7 in block y), 12 runs per cell, 20 000 experiments:
/// the rejection rate is at least 0.27.
/// Oracle: the normal approximation of the stratified difference, whose standard error over the
/// two blocks is sqrt((0.46 / 12 + 0.46 / 12) / 4) = 0.138, so a power of Phi(0.2 / 0.138 - 1.96)
/// = 0.30; the bound leaves 0.03 for the discreteness of 12 runs.
/// Bite: a test that never rejects (p of 1) gives 0 and turns it red.
#[test]
fn kt_power_at_0_2() {
    const TRIALS: u32 = 20_000;
    let blocks = [(0.3, 0.5), (0.5, 0.7)].map(|rates| Block {
        runs: (12, 12),
        rates,
    });
    let rejected = rejections_at_statistic(&blocks, TRIALS, 0x0BAD_5EED);
    let (power, half) = rate_of(rejected, TRIALS);
    println!("kt_power_at_0_2: {rejected}/{TRIALS} = {power:.4} (+-{half:.4})");
    assert!(power >= 0.27, "power {power:.4} is below 0.27");
}

/// One weighted experiment over two blocks of 6 runs per arm, each run weighted by `draw` from the
/// level of its block; 1 when the blocked test rejects.
fn weighted_rejection<F>(rng: &mut SplitMix64, levels: &[(f64, u32)], mut draw: F) -> u32
where
    F: FnMut(&mut SplitMix64, (f64, u32)) -> (f64, f64),
{
    let blocks: Vec<UnitBlock> = levels
        .iter()
        .map(|level| UnitBlock {
            a: (0..6).map(|_| draw(rng, *level)).collect(),
            b: (0..6).map(|_| draw(rng, *level)).collect(),
        })
        .collect();
    let blocked =
        test_blocked(&BlockedDesign::Weighted(&blocks), PERMUTATION_SEED).expect("a test");
    u32::from(blocked.p < ALPHA)
}

/// Guards: the validity of the weighted (permutation) test under H0, on the two kinds of weight.
/// Both arms draw at 0.4 in block x and 0.7 in block y, 6 runs per cell, 300 experiments each.
/// With the five weights of counts over 4 the statistic ties heavily and the test, which counts a
/// tie as at least as extreme, is conservative: its rate stays at or below the upper limit of the
/// 99 % interval of 0.05 (0.082 at 300 trials; measured 0.02 to 0.03). With weights on a grid of
/// 1 000 there are no ties and the rate lies inside the interval of 0.05 (half-width 0.032).
/// Oracle: the planted truth (no difference within any block) and the binomial variance of a rate
/// of 0.05 over 300 trials.
/// Bite: a constant p of 0.01 on the weighted path (it rejects every experiment) or of 1 (it
/// rejects none) leaves the interval of the continuous scenario.
#[test]
fn kt_h0_weighted_nominal() {
    const TRIALS: u32 = 300;
    const GRID: u32 = 1_000;
    const COUNTS: u32 = 4;
    // The two blocks: the pass rate of the counts and the same rate in thousandths.
    let levels = [(0.4, 400_u32), (0.7, 700)];
    let (tied, continuous) = simulate(TRIALS, 0x0E16_47ED, |rng| {
        let tied = weighted_rejection(rng, &levels, |rng, (rate, _)| {
            let count = u32::try_from(binomial(rng, COUNTS, rate)).unwrap_or(0);
            (f64::from(count), f64::from(COUNTS))
        });
        let continuous = weighted_rejection(rng, &levels, |rng, (_, top)| {
            let draw = u32::try_from(rng.next_u64() >> 32).unwrap_or(0);
            (f64::from(draw % top), f64::from(GRID))
        });
        (tied, continuous)
    });
    let (tied_rate, _) = rate_of(tied, TRIALS);
    let (continuous_rate, half) = rate_of(continuous, TRIALS);
    println!(
        "kt_h0_weighted_nominal: tied {tied}/{TRIALS} = {tied_rate:.4}, continuous {continuous}/{TRIALS} = {continuous_rate:.4} (+-{half:.4})"
    );
    assert!(
        within_upper(tied, TRIALS, ALPHA),
        "tied rejection rate {tied_rate:.4} above the upper limit of the 99 % interval of 0.05"
    );
    assert!(
        holds(continuous, TRIALS, ALPHA),
        "continuous rejection rate {continuous_rate:.4} outside the 99 % interval of 0.05"
    );
}

// ---- the report ------------------------------------------------------------------

/// A cell of a report design: its model, its block and its number of runs.
#[derive(Clone, Copy)]
struct Cell {
    model: &'static str,
    block: Option<&'static str>,
    runs: u32,
}

/// A report design: the runs of its cells and, for each run, the two records it may carry (a fail
/// and a pass on `E1`), indexed by the run's outcome.
struct Design {
    cells: Vec<Cell>,
    views: Vec<RunView>,
    records: Vec<[OutcomeRecord; 2]>,
    /// The cell of each run, by position in `cells`.
    cell_of: Vec<usize>,
}

impl Design {
    fn new(cells: &[Cell]) -> Self {
        let mut views = Vec::new();
        let mut records = Vec::new();
        let mut cell_of = Vec::new();
        for (at, cell) in cells.iter().enumerate() {
            for replicate in 1..=cell.runs {
                let mut spec = Spec::new(cell.model, replicate);
                if let Some(level) = cell.block {
                    spec.extra = vec![("plan.other", json!(level))];
                    spec.factors.push("plan.other");
                }
                let run = view(&spec);
                let n = views.len() + 1;
                records.push(["fail", "pass"].map(|status| {
                    analysis::record(
                        EVALUATOR,
                        run.manifest.run(),
                        &request(n),
                        "E1",
                        "gate",
                        (status, None, None),
                    )
                }));
                views.push(run);
                cell_of.push(at);
            }
        }
        Self {
            cells: cells.to_vec(),
            views,
            records,
            cell_of,
        }
    }

    /// The report over the runs carrying the record `outcomes` names for each.
    fn report(&self, outcomes: &[usize]) -> Report {
        let chosen = self
            .records
            .iter()
            .zip(outcomes)
            .map(|(held, outcome)| held.get(*outcome).expect("an outcome").clone());
        Report::build(ReportInput {
            selection: select(chosen),
            evaluator: EVALUATOR.parse::<NameVersion>().expect("name@version"),
            runs: self.views.clone(),
            unsealed: Vec::new(),
        })
        .expect("the report builds")
    }

    /// The rejection of `plan.model` by the report of an experiment whose cell `i` passes at rate
    /// `rates[i]`.
    fn rejects(&self, rates: &[f64], rng: &mut SplitMix64) -> bool {
        let passes = draw_binary(self, rates, rng);
        model_test(&self.report(&outcomes_of(self, &passes))).p < ALPHA
    }
}

/// The comparison of `plan.model` and its one tested entry.
fn model_test(report: &Report) -> &Tested {
    let comparison: &Comparison = report
        .comparisons
        .iter()
        .find(|c| c.factor.to_string() == "plan.model")
        .expect("a comparison of plan.model");
    let [Entry::Tested(tested)] = comparison.entries.as_slice() else {
        panic!("one tested entry: {:?}", comparison.entries);
    };
    tested
}

/// Draws one experiment of a design whose cell `i` passes at rate `rates[i]` and returns the
/// passes of each cell.
fn draw_binary(design: &Design, rates: &[f64], rng: &mut SplitMix64) -> Vec<usize> {
    design
        .cells
        .iter()
        .zip(rates)
        .map(|(cell, p)| binomial(rng, cell.runs, *p))
        .collect()
}

/// The outcome of each run when the first `passes[i]` runs of cell `i` pass.
fn outcomes_of(design: &Design, passes: &[usize]) -> Vec<usize> {
    let mut seen = vec![0_usize; passes.len()];
    design
        .cell_of
        .iter()
        .map(|cell| {
            let count = seen.get_mut(*cell).expect("a cell");
            *count += 1;
            let limit = *passes.get(*cell).expect("a cell");
            usize::from(*count <= limit)
        })
        .collect()
}

/// Two arms over blocks: the cells in the order alpha x, beta x, alpha y, beta y, ...; `runs` and
/// the model are given for each.
fn arms(blocks: &[(&'static str, u32, u32)]) -> Vec<Cell> {
    blocks
        .iter()
        .flat_map(|(block, alpha, beta)| {
            [("alpha", *alpha), ("beta", *beta)].map(|(model, runs)| Cell {
                model,
                block: Some(block),
                runs,
            })
        })
        .collect()
}

/// Guards: Simpson's paradox at the report. H0 holds within blocks (both arms pass at 0.8 in block
/// x and 0.2 in block y) but alpha runs mostly in x (20 and 5 runs) and beta mostly in y (5 and
/// 20), so the pooled arms differ (about 0.68 against 0.32). Over 200 experiments the blocked rate
/// lies in the 99 % interval of 0.05 (half-width 0.04); the pooled test of the same counts rejects
/// at a rate outside it.
/// Oracle: the planted truth, and the pooled rates computed from the allocation by arithmetic.
/// Bite: the blocks pooled in `Report::build` (no declared factor handed to `blocks_of`) and the
/// blocked rate leaves the interval.
#[test]
fn kt_simpson_blocked_holds() {
    const TRIALS: u32 = 200;
    let blocked = Design::new(&arms(&[("x", 20, 5), ("y", 5, 20)]));
    let pooled = Design::new(&["alpha", "beta"].map(|model| Cell {
        model,
        block: None,
        runs: 25,
    }));
    let (by_block, by_pool) = simulate(TRIALS, 0x0051_3350, |rng| {
        let passes = draw_binary(&blocked, &[0.8, 0.8, 0.2, 0.2], rng);
        let report = blocked.report(&outcomes_of(&blocked, &passes));
        let [ax, bx, ay, by] = passes.as_slice() else {
            panic!("four cells");
        };
        let flat = pooled.report(&outcomes_of(&pooled, &[ax + ay, bx + by]));
        (
            u32::from(model_test(&report).p < ALPHA),
            u32::from(model_test(&flat).p < ALPHA),
        )
    });
    println!("kt_simpson_blocked_holds: blocked {by_block}/{TRIALS}, pooled {by_pool}/{TRIALS}");
    assert!(
        holds(by_block, TRIALS, ALPHA),
        "blocked rate {by_block}/{TRIALS} outside the interval of 0.05"
    );
    assert!(
        !holds(by_pool, TRIALS, ALPHA),
        "pooled rate {by_pool}/{TRIALS} inside the interval of 0.05"
    );
}

/// Guards: the blocked test of unequal blocks under H0, at the report. Three blocks of unequal
/// size and unequal rate (alpha and beta runs 24 and 8 at 0.8, 16 and 16 at 0.5, 8 and 24 at
/// 0.2), both arms alike within every block; over 100 experiments the rejection rate lies in the
/// 99 % interval of 0.05 (half-width 0.056).
/// Oracle: the planted truth (no difference within any block) and the binomial variance of a rate
/// of 0.05 over 100 trials; pooled, the arms would pass at 0.60 and 0.40.
/// Bite: the blocks pooled in `Report::build` (no declared factor handed to `blocks_of`) and the
/// rate leaves the interval.
#[test]
fn kt_h0_unequal_blocks_nominal() {
    const TRIALS: u32 = 100;
    let design = Design::new(&arms(&[("x", 24, 8), ("y", 16, 16), ("z", 8, 24)]));
    let rates = [0.8, 0.8, 0.5, 0.5, 0.2, 0.2];
    let (rejected, _) = simulate(TRIALS, 0x0000_B10C, |rng| {
        (u32::from(design.rejects(&rates, rng)), 0)
    });
    let (rate, half) = rate_of(rejected, TRIALS);
    println!("kt_h0_unequal_blocks_nominal: {rejected}/{TRIALS} = {rate:.4} (+-{half:.4})");
    assert!(
        holds(rejected, TRIALS, ALPHA),
        "rejection rate {rate:.4} outside the 99 % interval of 0.05"
    );
}
