//! Resolves the references of an experiment file the way `candler run` does, for the guards that
//! plan or run over a file that holds one: the pin step over each tuple of reference-factor
//! levels, through one store, and the result laid over a base resolution that holds the facts.

use std::path::Path;
use std::sync::Arc;

use candler_core::resolve::config::{Config, ConfigEnv};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::{ResolveError, Resolver};
use candler_core::resolve::reference::PinStore;
use candler_core::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep};
use candler_core::resolve::steps::reference_pin::ReferencePinStep;
use candler_core::runner::references::{Resolved, resolve_each};
use candler_schemas::execution::{ExperimentFile, ReferencePin};

/// The resolutions of `file`, one for each tuple of its reference-factor levels, each `base` with
/// the pins and the sources of that tuple's references. `truth` is scanned as `ground_truth@1`
/// scans the pins.
///
/// # Errors
/// The [`ResolveError`] of the first tuple that is refused.
pub async fn resolve_references(
    file: &ExperimentFile,
    dir: &Path,
    store: &Arc<PinStore>,
    base: &Resolution,
    truth: Option<GroundTruth>,
) -> Result<Vec<Resolved>, ResolveError> {
    let config = Arc::new(Config::load(dir, &ConfigEnv::default()).expect("a config"));
    let mut resolver = Resolver::new(config).register(Box::new(
        ReferencePinStep::new(Arc::clone(store)).expect("a step"),
    ))?;
    if let Some(truth) = truth {
        resolver = resolver.register(Box::new(
            GroundTruthStep::new(truth, Arc::clone(store)).expect("a step"),
        ))?;
    }
    let fixed = FileValues::new(
        file.fixed()
            .iter()
            .map(|(path, value)| (path.clone(), value.clone())) // BORROW: the input owns its paths and values
            .collect(),
    )
    .relative_to(dir)?;
    let input = ResolveInput::new(Vec::new()).file(fixed);
    let mut each = resolve_each(file, dir, &resolver, &input).await?;
    for held in &mut each {
        let mut merged = base.clone();
        for value in &held.resolution.values {
            let pinned = value.value().is_some_and(|json| {
                serde_json::from_value::<ReferencePin>(json.as_value().clone()).is_ok() // BORROW: .clone() hands the JSON to the deserializer
            });
            if pinned {
                merged.values.push(value.clone()); // BORROW: the base owns the pin
                merged.sources.extend(
                    held.resolution
                        .sources
                        .iter()
                        .filter(|entry| entry.path() == value.path())
                        .cloned(), // BORROW: the base owns the source
                );
            }
        }
        held.resolution = merged;
    }
    Ok(each)
}
