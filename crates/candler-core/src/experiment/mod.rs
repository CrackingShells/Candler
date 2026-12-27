//! What an experiment file says, its inputs and its budget, and what a caller asks of one.

pub mod inputs;
#[cfg(unix)]
pub(crate) mod listing;
pub(crate) mod refusal;
#[cfg(unix)]
pub mod request;

use std::path::Path;

use candler_schemas::execution::{ExecutionError, ExperimentFile};

/// Reads the experiment file at `path`.
///
/// Each surface refuses a bad file in its own words, so the two ways of failing stay apart.
///
/// # Errors
/// The outer error when the file cannot be read, the inner one when what was read is not an
/// experiment.
pub(crate) fn read(path: &Path) -> std::io::Result<Result<ExperimentFile, ExecutionError>> {
    let text = std::fs::read_to_string(path)?;
    Ok(ExperimentFile::from_toml_str(&text))
}
