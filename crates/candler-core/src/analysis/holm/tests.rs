//! Guards for Holm's adjustment, against the second engine.

use candler_core::analysis::holm::holm;
use serde::Deserialize;

use crate::test_support::vectors::{close, vector};

#[derive(Deserialize)]
struct HolmRow {
    p: Vec<f64>,
    adjusted: Vec<f64>,
}

/// Guards: Holm's adjusted values for 212 lists (ties, zeros, ones, capped values, adjusted
/// values equal to alpha, m = 20), in the input order, to 1e-12.
/// Oracle: statsmodels `multipletests(method="holm")`.
/// Bite: Holm without the step-down maximum.
#[test]
fn t1_holm_matches_the_second_engine() {
    for (index, row) in vector::<HolmRow>("holm.toml").into_iter().enumerate() {
        let got = holm(&row.p).unwrap_or_else(|e| panic!("holm row {index}: {e}"));
        assert_eq!(got.len(), row.adjusted.len(), "holm row {index}: length");
        for (position, (have, want)) in got.iter().zip(&row.adjusted).enumerate() {
            close(
                &format!("holm row {index} position {position} of {:?}", row.p),
                *have,
                *want,
                1e-12,
            );
        }
    }
}
