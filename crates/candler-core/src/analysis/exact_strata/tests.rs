//! Guards for the exact conditional test against the convolution of scipy's hypergeometric pmfs.
//! The vectors are written by `tests/vectors/stats/gen_stats.py`; a row is never edited to make a
//! guard pass.

use candler_core::analysis::blocking::Stratum;
use candler_core::analysis::exact_strata::exact_conditional;
use serde::Deserialize;

use crate::test_support::vectors::{agrees, vector};

#[derive(Deserialize)]
struct ExactRow {
    a_k: Vec<u64>,
    a_n: Vec<u64>,
    b_k: Vec<u64>,
    b_n: Vec<u64>,
    p: f64,
}

/// Guards: the mid-p of the exact conditional test of every `exact.toml` row (2 to 4 blocks,
/// zero margins included), to a relative 1e-12.
/// Oracle: the convolution of scipy `hypergeom` pmfs, asserted by the generator against exact
/// rational convolution and brute-force enumeration of every table set.
/// Bite: the last block left out of the convolution.
#[test]
fn exact_strata_matches_convolution() {
    let rows = vector::<ExactRow>("exact.toml");
    for row in &rows {
        let blocks = row.a_k.len();
        assert!(
            [row.a_n.len(), row.b_k.len(), row.b_n.len()]
                .iter()
                .all(|len| *len == blocks),
            "a row has ragged block lists: {:?}",
            row.a_n
        );
        let strata: Vec<Stratum> = (0..blocks)
            .map(|k| Stratum {
                key: Vec::new(),
                a: (
                    *row.a_k.get(k).expect("same length"),
                    *row.a_n.get(k).expect("same length"),
                ),
                b: (
                    *row.b_k.get(k).expect("same length"),
                    *row.b_n.get(k).expect("same length"),
                ),
            })
            .collect();
        let got = exact_conditional(&strata).unwrap_or_else(|e| panic!("{:?}: {e}", row.a_n));
        assert!(
            agrees(got, row.p),
            "blocks a {:?}/{:?}, b {:?}/{:?}: got {got:?}, the convolution has {:?}",
            row.a_k,
            row.a_n,
            row.b_k,
            row.b_n,
            row.p
        );
    }
}
