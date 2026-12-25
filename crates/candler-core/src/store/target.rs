//! What a caller can name a run by: its directory, or the start of its key.

use std::ffi::OsStr;
use std::path::Path;
use std::str::FromStr as _;

use candler_schemas::primitives::RunKey;

use super::{Store, StoreError};
use crate::ops::refusal::OpRefusal;

/// How many candidates an ambiguous key prefix lists.
const CANDIDATES: usize = 5;

/// The fewest characters a key prefix has.
const MIN_PREFIX: usize = 6;

/// Whether `text` can be the start of a run key: at least [`MIN_PREFIX`] characters of the digits of
/// a cell digest and of the `-r<replicate>-a<attempt>` that follows it.
pub(crate) fn looks_like_key_prefix(text: &str) -> bool {
    text.len() >= MIN_PREFIX
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, 'a'..='f' | 'r' | '-'))
}

/// The run the directory `dir` holds, with the store two levels up. `given` is the path the caller
/// wrote, which a refusal names.
///
/// # Errors
/// [`OpRefusal::RunDirectoryInvalid`] for a directory that no store holds as a run.
pub(crate) fn run_directory(dir: &Path, given: &Path) -> Result<(Store, RunKey), OpRefusal> {
    let fail = |detail: String| OpRefusal::RunDirectoryInvalid {
        path: given.display().to_string(),
        detail,
    };
    let key = dir
        .file_name()
        .and_then(OsStr::to_str)
        .and_then(|name| RunKey::from_str(name).ok())
        .ok_or_else(|| fail(String::from("the directory is not named by a run key")))?;
    let runs = dir
        .parent()
        .filter(|parent| parent.file_name().and_then(OsStr::to_str) == Some("runs"))
        .ok_or_else(|| {
            fail(String::from(
                "the directory is not under a `runs` directory",
            ))
        })?;
    let root = runs
        .parent()
        .ok_or_else(|| fail(String::from("the `runs` directory has no parent")))?;
    let store = Store::open(root).map_err(|e| fail(format!("no store above it: {e}")))?;
    Ok((store, key))
}

impl Store {
    /// The keys of the runs that start with `prefix`, in key order.
    ///
    /// # Errors
    /// Returns [`StoreError::Io`] when the runs directory cannot be listed.
    pub(crate) fn runs_with_prefix(&self, prefix: &str) -> Result<Vec<RunKey>, StoreError> {
        Ok(self
            .runs()?
            .into_iter()
            .map(|entry| entry.key)
            .filter(|key| key.to_string().starts_with(prefix))
            .collect())
    }
}

/// The one run of `matches`, the runs whose key starts with `prefix`.
///
/// # Errors
/// [`OpRefusal::NoSuchRun`] for none and [`OpRefusal::AmbiguousRun`] for several, listing some.
pub(crate) fn only_run(prefix: &str, matches: &[RunKey]) -> Result<RunKey, OpRefusal> {
    match matches {
        [] => Err(OpRefusal::NoSuchRun {
            target: prefix.to_owned(), // BORROW: the refusal owns the target
        }),
        // BORROW: the caller owns the key
        [only] => Ok(only.clone()),
        many => {
            let listed: Vec<String> = many
                .iter()
                .take(CANDIDATES)
                .map(ToString::to_string)
                .collect();
            let more = many.len().saturating_sub(CANDIDATES);
            let tail = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            Err(OpRefusal::AmbiguousRun {
                target: prefix.to_owned(), // BORROW: the refusal owns the target
                count: many.len(),
                listed: listed.join(", "),
                tail,
            })
        }
    }
}
