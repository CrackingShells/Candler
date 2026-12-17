//! Guards for the `BCa` interval against its Python twin and scipy. The twin and scipy wrote
//! `tests/vectors/stats/bca.toml` (`gen_stats.py`, which reads no Candler file); a vector row is
//! never edited to make a guard pass.

use candler_core::analysis::bca::{jackknife_acceleration, stratified_bca};
use candler_core::analysis::permutation::UnitBlock;
use serde::Deserialize;

use crate::test_support::design::Design;
use crate::test_support::vectors::{close_relative, vector};

#[derive(Deserialize)]
struct BcaRow {
    name: String,
    seed: u64,
    b: u32,
    level: f64,
    #[serde(flatten)]
    design: Design,
    low: f64,
    high: f64,
}

/// Guards: the `BCa` endpoints (the bias correction, the jackknife acceleration and the
/// interpolated quantiles) are the twin's, for one to three blocks, a binary design with many
/// ties and a degenerate block beside a varying one.
/// Oracle: the twin, whose endpoints the generator holds within 3 Monte Carlo SE of scipy's
/// `bootstrap(method="BCa")` mean over 20 seeds for one block.
/// Bite: the acceleration forced to 0 (the bias-corrected percentile interval).
#[test]
fn bca_matches_twin() {
    for row in vector::<BcaRow>("bca.toml") {
        let blocks = row.design.blocks(|a, b| UnitBlock { a, b });
        let (low, high) = stratified_bca(&blocks, row.b, row.level, row.seed)
            .unwrap_or_else(|e| panic!("{}: {e}", row.name));
        close_relative(&format!("{} low", row.name), low, row.low);
        close_relative(&format!("{} high", row.name), high, row.high);
    }
}

/// Guards: a block whose runs are all equal gives a defined result: with no other block the
/// interval is the point `(T, T)` and `a = 0`; beside a varying block the interval is finite and
/// ordered.
/// Oracle: the documented result of the module (arithmetic: `T = 1/2 - 1/2 = 0`), and finiteness.
/// Bite: the all-equal check of `jackknife_acceleration` removed, so a degenerate block divides 0 by 0.
#[test]
fn bca_degenerate_block() {
    let flat = UnitBlock {
        a: vec![(1.0, 2.0); 4],
        b: vec![(1.0, 2.0); 5],
    };
    let alone = [flat.clone()];
    assert_eq!(stratified_bca(&alone, 200, 0.95, 3), Ok((0.0, 0.0)));
    assert_eq!(jackknife_acceleration(&alone), Ok(0.0));
    let varying = UnitBlock {
        a: vec![(0.0, 2.0), (1.0, 2.0), (2.0, 2.0), (1.0, 2.0)],
        b: vec![(2.0, 2.0), (1.0, 2.0), (2.0, 2.0), (0.0, 2.0)],
    };
    let (low, high) =
        stratified_bca(&[flat, varying], 500, 0.95, 3).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        low.is_finite() && high.is_finite() && low <= high,
        "({low}, {high})"
    );
}
