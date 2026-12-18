//! Guards that cross the modules of the statistics: the edges every step shares, and the error
//! rates of the blocked tests on simulated experiments of known truth.

mod edges;
mod known_truth;

use crate::analysis::blocking::Stratum;

/// The blocks of a vector row written as four parallel lists, one entry per block.
pub(super) fn strata(a_k: &[u64], a_n: &[u64], b_k: &[u64], b_n: &[u64]) -> Vec<Stratum> {
    assert!(
        [a_n.len(), b_k.len(), b_n.len()]
            .iter()
            .all(|len| *len == a_k.len()),
        "a row has ragged block lists: {a_n:?}"
    );
    a_k.iter()
        .zip(a_n)
        .zip(b_k.iter().zip(b_n))
        .map(|((&ak, &an), (&bk, &bn))| Stratum {
            key: Vec::new(),
            a: (ak, an),
            b: (bk, bn),
        })
        .collect()
}
