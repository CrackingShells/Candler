//! Candler's default statistics: Wilson intervals, the exact mid-p test, Newcombe's difference
//! interval and Holm's adjustment.

use candler_schemas::values::ValueSource;
use statrs::distribution::{ContinuousCDF as _, Normal};

pub(crate) mod bca;
pub mod blocking;
pub(crate) mod cmh;
pub mod error;
pub(crate) mod exact_strata;
pub(crate) mod holm;
#[cfg(unix)]
pub(crate) mod inspect;
pub(crate) mod midp;
pub(crate) mod newcombe;
pub(crate) mod permutation;
pub mod record;
pub mod refusal;
pub mod report;
pub mod spend;
pub(crate) mod splitmix;
pub mod summary;
pub mod tally;
pub mod wilson;

use error::StatsError;

/// The significance level of every default test and the miss rate of every default interval.
const ALPHA: f64 = 0.05;

/// Where `ALPHA` comes from: the default the core ships.
#[must_use]
pub const fn alpha_source() -> ValueSource {
    ValueSource::CoreDefault
}

/// The two-sided normal quantile for `ALPHA`.
///
/// # Errors
/// Returns [`StatsError::Distribution`] if the normal distribution library refuses its
/// parameters, which it does not for the standard normal.
pub fn z_two_sided() -> Result<f64, StatsError> {
    let normal = Normal::new(0.0, 1.0).map_err(|e| StatsError::Distribution(e.to_string()))?;
    Ok(normal.inverse_cdf(1.0 - ALPHA / 2.0))
}

#[cfg(test)]
mod tests;
