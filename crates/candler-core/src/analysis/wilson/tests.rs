//! Guards for the Wilson interval, against the second engine.

use candler_core::analysis::wilson::{Counts, wilson};
use serde::Deserialize;

use crate::test_support::vectors::{close, vector};

#[derive(Deserialize)]
struct WilsonRow {
    k: u64,
    n: u64,
    lo: f64,
    hi: f64,
}

/// Guards: the Wilson 95 % limits for 179 (k, n) pairs, n from 1 to 100 and every k, agree with
/// the second engine to 1e-9, so a Wald interval, a hard-coded z or a continuity correction is
/// seen.
/// Oracle: statsmodels `proportion_confint(method="wilson")`, which the generator cross-checked
/// against scipy's `binomtest(..).proportion_ci(method="wilson")`.
/// Bite: the Wald interval in place of Wilson; `z` written as 1.96.
#[test]
fn t1_wilson_matches_the_second_engine() {
    for row in vector::<WilsonRow>("wilson.toml") {
        let label = format!("wilson {}/{}", row.k, row.n);
        let got = wilson(Counts::new(row.k, row.n).expect("counts"))
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        close(&format!("{label} lo"), got.lo(), row.lo, 1e-9);
        close(&format!("{label} hi"), got.hi(), row.hi, 1e-9);
    }
}
