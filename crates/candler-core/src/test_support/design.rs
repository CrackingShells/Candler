//! A flattened resampling design of the vector files, and the blocks it holds.
//!
//! The permutation and the `BCa` vectors share one layout: the runs of each block taken in order
//! from flat lists. This file names no module of the core, so the caller builds its own block type.

use serde::Deserialize;

/// The runs of every block of a design, flattened: the sizes of each arm's blocks and the numerator
/// and denominator of each run's weight.
#[derive(Deserialize)]
pub struct Design {
    a_sizes: Vec<usize>,
    b_sizes: Vec<usize>,
    a_num: Vec<f64>,
    a_den: Vec<f64>,
    b_num: Vec<f64>,
    b_den: Vec<f64>,
}

/// One arm's runs in a block, as `(numerator, denominator)`.
pub type Units = Vec<(f64, f64)>;

impl Design {
    /// The blocks of the design, each made by `make` from the runs of arm A and of arm B, taken in
    /// order from the flat lists.
    pub fn blocks<T>(&self, make: impl Fn(Units, Units) -> T) -> Vec<T> {
        let mut a = self.a_num.iter().zip(&self.a_den).map(|(&n, &d)| (n, d));
        let mut b = self.b_num.iter().zip(&self.b_den).map(|(&n, &d)| (n, d));
        self.a_sizes
            .iter()
            .zip(&self.b_sizes)
            .map(|(&na, &nb)| make(a.by_ref().take(na).collect(), b.by_ref().take(nb).collect()))
            .collect()
    }
}
