//! Guards for the stratified permutation test against its Python twin, exact arithmetic and scipy.
//! The twin, scipy and exact enumeration wrote `tests/vectors/stats/permutation.toml`
//! (`gen_stats.py`, which reads no Candler file); a vector row is never edited to make a guard
//! pass.

use candler_core::analysis::permutation::{UnitBlock, stratified_permutation};
use serde::Deserialize;

use crate::test_support::design::Design;
use crate::test_support::vectors::{close_relative, vector};

#[derive(Deserialize)]
struct PermRow {
    name: String,
    seed: u64,
    b: u32,
    #[serde(flatten)]
    design: Design,
    statistic: f64,
    p: f64,
    extreme: u32,
}

/// Guards: the statistic, the extreme count and the p-value of the stratified permutation test
/// are the twin's, for blocks of one to three strata, equal data and a design whose block rates
/// are 0 and 1.
/// Oracle: the twin, whose p the generator holds within 3 Monte Carlo SE of the exact p over
/// every within-block relabelling and of scipy's `permutation_test`.
/// Bite: `p` written `extreme / B`, without the observed labelling.
#[test]
fn permutation_matches_twin() {
    for row in vector::<PermRow>("permutation.toml") {
        let blocks = row.design.blocks(|a, b| UnitBlock { a, b });
        let got = stratified_permutation(&blocks, row.b, row.seed)
            .unwrap_or_else(|e| panic!("{}: {e}", row.name));
        close_relative(
            &format!("{} statistic", row.name),
            got.statistic,
            row.statistic,
        );
        close_relative(&format!("{} p", row.name), got.p, row.p);
        assert_eq!(got.extreme, row.extreme, "{} extreme", row.name);
    }
}

/// Guards: labels are shuffled within each block, never across blocks. Two blocks, rates 0 and 1,
/// B differing from A by one run in each: `T = 1/6`, and each block's difference is `+-1/6` with
/// equal chance, so `|T*| >= 1/6` exactly when the two agree, `p = 1/2`. A shuffle across blocks
/// mixes the rate-0 and rate-1 runs, so `|T*|` reaches `1/6` far less often than half the time and `p` is about 0.26.
/// Oracle: exact arithmetic, `p = 1/2`, held to 3 Monte Carlo SE at B = 10 000.
/// Bite: the runs of all blocks pooled into one pool before the shuffle.
#[test]
fn permutation_stays_within_blocks() {
    let a1 = vec![(0.0, 1.0); 6];
    let mut b1 = vec![(0.0, 1.0); 5];
    b1.push((1.0, 1.0));
    let mut a2 = vec![(1.0, 1.0); 5];
    a2.push((0.0, 1.0));
    let b2 = vec![(1.0, 1.0); 6];
    let blocks = [UnitBlock { a: a1, b: b1 }, UnitBlock { a: a2, b: b2 }];
    let got = stratified_permutation(&blocks, 10_000, 7).unwrap_or_else(|e| panic!("{e}"));
    close_relative("statistic", got.statistic, 1.0 / 6.0);
    let se = (0.25_f64 / 10_000.0).sqrt();
    assert!(
        (got.p - 0.5).abs() <= 3.0 * se,
        "p {} is not within 3 SE ({}) of 1/2",
        got.p,
        3.0 * se
    );
}

/// Guards: `p = (b + 1) / (B + 1)`, so the observed labelling counts once and `p` is never 0, and
/// when every permuted statistic ties with the observed one, `p = 1`.
/// Oracle: arithmetic. All 20 A runs fail and all 20 B runs pass, so only two of the
/// C(40, 20) relabellings reach `|T| = 1` and 100 replicates see none: `p = 1/101`. Equal data tie
/// in every replicate: `p = 101/101`.
/// Bite: `p` written `extreme / B`, which is 0 when no replicate reaches the observed statistic.
#[test]
fn p_counts_the_observed_once() {
    let separated = [UnitBlock {
        a: vec![(0.0, 1.0); 20],
        b: vec![(1.0, 1.0); 20],
    }];
    let got = stratified_permutation(&separated, 100, 1).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got.extreme, 0);
    close_relative("statistic", got.statistic, 1.0);
    close_relative("p of the observed alone", got.p, 1.0 / 101.0);
    let equal = [UnitBlock {
        a: vec![(1.0, 2.0); 4],
        b: vec![(1.0, 2.0); 4],
    }];
    let got = stratified_permutation(&equal, 100, 1).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got.extreme, 100);
    close_relative("p of full ties", got.p, 1.0);
}
