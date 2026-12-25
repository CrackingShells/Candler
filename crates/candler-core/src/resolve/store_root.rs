//! The store root a caller's request settles on: the store it names, else the configuration's
//! `store.root`, else the core default, as the resolver layers them.

use std::path::{Path, PathBuf};

use candler_schemas::primitives::FieldPath;

use super::config::Config;
use super::layers::{Resolution, ResolveInput};
use super::preflight::{ResolveError, Resolver};
use crate::ops::refusal::OpRefusal;

/// The path of the store root among the resolved settings.
const STORE_ROOT: &str = "store.root";

/// Runs the preflight of `resolver`, with `explicit` (`--store` or `CANDLER_STORE`) as the
/// explicit store root when given.
///
/// # Errors
/// Returns [`ResolveError`] when the values cannot be layered or a step fails.
pub async fn resolve_with_store(
    explicit: Option<&Path>,
    config: &Config,
    resolver: &Resolver,
) -> Result<Resolution, ResolveError> {
    let mut input = ResolveInput::new(Vec::new());
    if let Some(store) = explicit {
        let path: FieldPath = STORE_ROOT.parse()?;
        input = input.explicit_path(config, path, store)?;
    }
    resolver.resolve(input).await
}

/// The store root a resolution settled on.
///
/// # Errors
/// [`OpRefusal::NoStore`] when neither the caller nor the configuration names one.
pub fn resolved_root(resolution: &Resolution) -> Result<PathBuf, OpRefusal> {
    resolution
        .settings
        .iter()
        // BORROW: explicit .as_str() to compare the path text
        .find(|entry| entry.path().as_str() == STORE_ROOT)
        .and_then(|entry| entry.value())
        .and_then(|value| value.as_value().as_str())
        .map(PathBuf::from)
        .ok_or(OpRefusal::NoStore)
}
