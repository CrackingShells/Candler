//! Guards for Newcombe's difference interval, against the second engine.

use candler_core::analysis::newcombe::newcombe_difference;
use candler_core::analysis::wilson::Counts;
use serde::Deserialize;

use crate::test_support::vectors::{close, vector};

#[derive(Deserialize)]
struct NewcombeRow {
    k1: u64,
    n1: u64,
    k2: u64,
    n2: u64,
    diff: f64,
    lo: f64,
    hi: f64,
}

/// Guards: Newcombe's hybrid score difference and both limits for 576 pairs of counts, to 1e-9,
/// so the Wald difference interval, a continuity correction or a swapped limit is seen.
/// Oracle: statsmodels `confint_proportions_2indep(method="newcomb", compare="diff")`, which
/// the generator re-derived from scipy's Wilson limits with Newcombe's formula.
/// Bite: the Wald difference interval in place of Newcombe's.
#[test]
fn t1_newcombe_matches_the_second_engine() {
    for row in vector::<NewcombeRow>("newcombe.toml") {
        let label = format!("newcombe {}/{} minus {}/{}", row.k1, row.n1, row.k2, row.n2);
        let got = newcombe_difference(
            Counts::new(row.k1, row.n1).expect("counts"),
            Counts::new(row.k2, row.n2).expect("counts"),
        )
        .unwrap_or_else(|e| panic!("{label}: {e}"));
        close(&format!("{label} diff"), got.diff(), row.diff, 1e-9);
        close(&format!("{label} lo"), got.lo(), row.lo, 1e-9);
        close(&format!("{label} hi"), got.hi(), row.hi, 1e-9);
    }
}
