//! Guards for the mid-p against scipy's hypergeometric. The vectors are written by
//! `tests/vectors/stats/gen_stats.py`; a row is never edited to make a guard pass.

use candler_core::analysis::blocking::Stratum;
use candler_core::analysis::midp::midp_two_sided;
use serde::Deserialize;

use crate::test_support::vectors::{agrees, vector};

#[derive(Deserialize)]
struct MidpRow {
    a_k: u64,
    a_n: u64,
    b_k: u64,
    b_n: u64,
    p: f64,
    tie: bool,
}

/// Guards: Fisher's two-sided mid-p of every `midp.toml` row (every table with up to 12 runs per
/// arm, empty arms and zero or full passes included, a sample up to 200 runs per arm, and the
/// equal-arm tie tables), to a relative 1e-12; at least 100 rows have another table exactly as
/// likely as the observed one.
/// Oracle: scipy `hypergeom` pmfs, themselves asserted by the generator against exact rational
/// arithmetic and brute-force enumeration.
/// Bite: the half dropped from the tied tables (the mid-p becomes Fisher's p). It also turns red
/// with `TIE_TOLERANCE` set to 0, the Bite of the plain Fisher tie guard this one replaced.
#[test]
fn midp_matches_scipy_hypergeom() {
    let rows = vector::<MidpRow>("midp.toml");
    let ties = rows.iter().filter(|row| row.tie).count();
    assert!(ties >= 100, "the vector holds {ties} tie rows");
    for row in &rows {
        let table = Stratum {
            key: Vec::new(),
            a: (row.a_k, row.a_n),
            b: (row.b_k, row.b_n),
        };
        let got = midp_two_sided(&table).unwrap_or_else(|e| {
            panic!(
                "{}/{} against {}/{}: {e}",
                row.a_k, row.a_n, row.b_k, row.b_n
            )
        });
        assert!(
            agrees(got, row.p),
            "{}/{} against {}/{}: got {got:?}, scipy has {:?}",
            row.a_k,
            row.a_n,
            row.b_k,
            row.b_n,
            row.p
        );
    }
}
