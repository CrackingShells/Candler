//! The vector files of the statistics guards and the closeness checks that compare against them.
//!
//! A vector file under `tests/vectors/stats/` holds the values that scipy and statsmodels wrote
//! (`gen_stats.py`, which reads no Candler file); a row is never edited to make a guard pass. This
//! file names no module of the core.

use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Deserialize)]
struct Vectors<R> {
    rows: Vec<R>,
}

/// The rows of one vector file, in file order.
///
/// # Panics
///
/// Panics when the file cannot be read or parsed, or holds no row.
pub fn vector<R: DeserializeOwned>(file: &str) -> Vec<R> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/vectors/stats")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let parsed: Vectors<R> = toml::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
    assert!(!parsed.rows.is_empty(), "{file} has no rows");
    parsed.rows
}

/// Checks that `got` is within `tolerance` of the second engine's `want`.
///
/// # Panics
///
/// Panics, naming `label`, when it is not.
pub fn close(label: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{label}: got {got:?}, the second engine has {want:?} (tolerance {tolerance:e})"
    );
}

/// Checks that `got` is within 1e-12 of `want`, relative to `want` once it is above 1.
///
/// # Panics
///
/// Panics, naming `label`, when it is not.
pub fn close_relative(label: &str, got: f64, want: f64) {
    let tolerance = 1e-12 * want.abs().max(1.0);
    assert!(
        (got - want).abs() <= tolerance,
        "{label}: got {got}, want {want}"
    );
}

/// Whether `got` is within a relative 1e-12 of `want`.
#[must_use]
pub fn agrees(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-12 * want.abs().max(f64::MIN_POSITIVE)
}
