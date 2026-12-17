//! The references of a plan: each distinct reference pinned once through the plan's `PinStore`,
//! and the pins the planner swaps for the raw tables a cell holds.
//!
//! An experiment file's cells hold each reference as the table the author wrote, at a path that
//! takes one, whether the table is fixed or a factor level. The resolver pins what it resolves;
//! the cells do not pass through it, so [`resolve_each`] resolves each tuple of them, through
//! the same store, the same location rule and the same refusals as `reference_pin@1`.

use std::path::Path;
use std::sync::Arc;

use candler_schemas::execution::{ExperimentFile, Level, Reference, ReferencePin};
use candler_schemas::primitives::FieldPath;
use candler_schemas::values::{JsonValue, SourceEntry, ValueSource};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::resolve::layers::{FileValues, Resolution, ResolveInput};
use crate::resolve::preflight::{PreflightError, ResolveError, Resolver};
use crate::resolve::reference::{PinError, PinStore, Pinned, references_in};
use crate::resolve::steps::reference_pin::ReferenceRefusal;
use crate::runner::plan::{PlanError, differ};

/// The levels, by factor index, a cell holds of the factors that hold a reference: the key of the
/// resolution the cell is resolved under.
pub(crate) type Tuple = Vec<(usize, usize)>;

/// A resolution with the tuple of reference-factor levels it was resolved for. A plan with no
/// reference factor holds one, under the empty tuple.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolved {
    /// The levels of the reference factors this resolution is for.
    pub tuple: Tuple,
    /// The resolution: its values hold each reference of the tuple as its pin.
    pub resolution: Resolution,
}

/// Whether the path text `inner` is `outer` or lies below it.
pub(crate) fn below(outer: &str, inner: &str) -> bool {
    inner == outer
        || inner
            .strip_prefix(outer)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// The indices of the factors one of whose levels holds a reference, in written order.
pub(crate) fn reference_factors(file: &ExperimentFile) -> Vec<usize> {
    file.factors()
        .iter()
        .enumerate()
        .filter(|(_, factor)| {
            factor.levels.iter().any(|level| {
                let table = match level {
                    Level::Value(value) => value.as_value().clone(), // BORROW: the walk reads an owned value
                    Level::Fill(table) => Value::Object(table.clone()), // BORROW: the walk reads an owned value
                    _ => return false, // EXPLICIT: a level of another kind holds no reference
                };
                !references_in(&factor.path, &table).is_empty()
            })
        })
        .map(|(index, _)| index)
        .collect()
}

/// What the resolver is given for each tuple of reference-factor levels the cells hold: the
/// tuple, and the values of one cell of it at the paths of those factors. Without a reference
/// factor, one empty tuple.
fn reference_inputs(file: &ExperimentFile) -> Vec<(Tuple, Vec<(FieldPath, JsonValue)>)> {
    let factors = reference_factors(file);
    let mut found: Vec<(Tuple, Vec<(FieldPath, JsonValue)>)> = Vec::new();
    for cell in file.cells() {
        let tuple: Tuple = factors
            .iter()
            .filter_map(|factor| cell.levels.get(*factor).map(|level| (*factor, *level)))
            .collect();
        if found.iter().any(|(held, _)| *held == tuple) {
            continue;
        }
        let owned: Vec<&FieldPath> = factors
            .iter()
            .filter_map(|factor| file.factors().get(*factor).map(|held| &held.path))
            .collect();
        let values = cell
            .values
            .iter()
            .filter(|value| {
                owned.iter().any(|path| {
                    let (own, held) = (path.as_str(), value.path().as_str());
                    below(own, held) || below(held, own)
                })
            })
            // each reference at its own path: a cell holds `instructions.global` whole
            .flat_map(|value| {
                let held = value
                    .value()
                    .map(|json| references_in(value.path(), json.as_value()))
                    .unwrap_or_default();
                held.into_iter()
                    .filter_map(|(path, table)| Some((path, JsonValue::new(table).ok()?)))
            })
            .collect();
        found.push((tuple, values));
    }
    found
}

/// Resolves `input` once for each tuple of reference-factor levels of `file`, each time with the
/// references of that tuple, read against `dir`, the directory of the experiment file. Every
/// resolution pins through the resolver's one store, so a reference is extracted once however many
/// tuples hold it.
///
/// # Errors
/// The [`ResolveError`] of the first tuple that does not resolve.
pub async fn resolve_each(
    file: &ExperimentFile,
    dir: &Path,
    resolver: &Resolver,
    input: &ResolveInput,
) -> Result<Vec<Resolved>, ResolveError> {
    let mut made = Vec::new();
    for (tuple, values) in reference_inputs(file) {
        let mut each = input.clone(); // BORROW: each tuple resolves its own input
        if !values.is_empty() {
            let located = FileValues::new(values).relative_to(dir)?;
            match each.file.as_mut() {
                Some(held) => {
                    for (path, value) in located.values {
                        // a table the file fixes whole already gives its members
                        if !held.values.iter().any(|(own, _)| *own == path) {
                            held.values.push((path, value));
                        }
                    }
                }
                None => each = each.file(located),
            }
        }
        let resolution = resolver.resolve(each).await?;
        made.push(Resolved { tuple, resolution });
    }
    Ok(made)
}

/// Pins each reference of the resolutions again, in the process that runs the job, through
/// `store`, and refuses a tree that is not the one the plan pinned: a runner never stages a tree
/// other than the one its cells hold the pin of. A pin two resolutions share is read once.
///
/// # Errors
/// [`PlanError::Changed`] listing each reference whose pin moved, and the errors of
/// [`extraction_of`] for a reference that cannot be read.
pub(crate) async fn repin(resolved: &[Resolved], store: &PinStore) -> Result<(), PlanError> {
    let mut moved = Vec::new();
    let mut seen: Vec<ReferencePin> = Vec::new();
    for held in resolved {
        let level = &held.resolution;
        for value in &level.values {
            let Some(json) = value.value() else { continue };
            for (path, table) in references_in(value.path(), json.as_value()) {
                let Ok(pin) = serde_json::from_value::<ReferencePin>(table) else {
                    continue;
                };
                let Some(ValueSource::Derived {
                    from: Some(source), ..
                }) = level
                    .sources
                    .iter()
                    .find(|entry| *entry.path() == path)
                    .map(SourceEntry::source)
                else {
                    continue;
                };
                if seen.contains(&pin) {
                    continue;
                }
                let pinned = pin_once(store, &path, &pin_reference(source, &pin)).await?;
                moved.extend(differ(
                    path.as_str(),
                    Some(json!(pin)),
                    Some(json!(pinned.pin())),
                ));
                seen.push(pin);
            }
        }
    }
    if moved.is_empty() {
        Ok(())
    } else {
        Err(PlanError::Changed(moved))
    }
}

/// The extraction of `pin`, the pin of the reference at `path` that a cell holds: the one the
/// store made when a plan pinned it, or, for a pin the plan no longer holds (a cell replayed as
/// it was stored, whose tag has moved since), the tree `source` gives at the pin's own commit.
/// Either way the tree is the one the pin names.
///
/// # Errors
/// [`PlanError::Changed`] when the tree `source` gives is not the pinned one, and the errors of
/// [`resolve_each`] for a source that cannot be read.
pub(crate) async fn extraction_of(
    store: &PinStore,
    path: &FieldPath,
    source: Option<&str>,
    pin: &ReferencePin,
) -> Result<Arc<Pinned>, PlanError> {
    if let Some(held) = store.held(pin) {
        return Ok(held);
    }
    // the tag may have moved since the pin was made: the commit is what names the tree
    let mut at_commit = pin.clone(); // BORROW: the reference is read from a copy
    at_commit.tag = None;
    let reference = source
        .map(|source| pin_reference(source, &at_commit))
        .ok_or_else(|| {
            failed(format!(
                "the reference at `{path}` names no source to read it from"
            ))
        })?;
    let pinned = pin_once(store, path, &reference).await?;
    match differ(
        path.as_str(),
        Some(json!(pin.digest)),
        Some(json!(pinned.pin().digest)),
    ) {
        None => Ok(pinned),
        Some(moved) => Err(PlanError::Changed(vec![moved])),
    }
}

/// The reference a pin was made from, read at `source`: the path, tag and commit it names.
fn pin_reference(source: &str, pin: &ReferencePin) -> Reference {
    let mut reference = Reference::new(source);
    // BORROW: .clone() gives the reference its own path, tag and commit
    reference.path.clone_from(&pin.path);
    reference.tag.clone_from(&pin.tag);
    reference.commit.clone_from(&pin.commit);
    reference
}

/// The pin and extraction of `reference` at `path`, through `store`, with the refusals of
/// `reference_pin@1`: one cause, one code.
async fn pin_once(
    store: &PinStore,
    path: &FieldPath,
    reference: &Reference,
) -> Result<Arc<Pinned>, PlanError> {
    match store.pin(reference).await {
        Ok(pinned) => Ok(pinned),
        Err(PinError::NotLocal { source }) => {
            Err(ReferenceRefusal::not_local(path, &source).into())
        }
        Err(PinError::Failed(error)) => Err(failed(format!("the reference at `{path}`: {error}"))),
    }
}

/// The plan error of a reference that cannot be pinned for a reason other than its source.
fn failed(detail: impl std::fmt::Display) -> PlanError {
    PlanError::Pin(PreflightError::Failed {
        detail: detail.to_string(), // BORROW: .to_string() gives owned text
    })
}

#[cfg(test)]
mod tests {
    use candler_schemas::execution::EventPayload;
    use candler_schemas::primitives::RunKey;

    use super::*;
    use crate::supervise::{EventSink, Supervisor};

    struct Silent;

    impl EventSink for Silent {
        fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
    }

    /// Guards: the supervisor pins each source again and refuses a tree that is no longer the one
    /// the plan pinned: a runner never stages other bytes than its cells hold the pin of.
    /// Oracle: the file's bytes are changed between the pin of the plan and the pin of the
    /// supervisor; the refusal is `PlanError::Changed` at the reference's path.
    /// Bite: skip the comparison in `repin`, and the changed tree is staged under the old pin.
    #[tokio::test]
    async fn a_tree_that_moved_since_the_plan_is_refused_by_the_supervisor() {
        let dir = tempfile::tempdir().expect("a temp dir");
        std::fs::write(dir.path().join("a.md"), "be brief\n").expect("a file");
        let new_store = || {
            // TRAIT_OBJECT: the supervisor reports to no job
            let sink: Arc<dyn EventSink> = Arc::new(Silent);
            PinStore::new(Arc::new(Supervisor::new(sink)))
        };
        let source = dir.path().display().to_string();
        let path = "instructions.workspace".parse().expect("a path");
        let mut reference = Reference::new(source.as_str());
        reference.path = Some("a.md".parse().expect("a relative path"));
        let pinned = pin_once(&new_store(), &path, &reference)
            .await
            .expect("pinned");
        let resolution: Resolution = serde_json::from_value(json!({
            "values": [{"path": "instructions.workspace", "value": pinned.pin()}],
            "settings": [],
            "sources": [{"path": "instructions.workspace", "source": {"kind": "derived", "step": "reference_pin@1", "from": source}}],
            "preflight": [],
        }))
        .expect("a resolution");
        let resolved = vec![Resolved {
            tuple: Vec::new(),
            resolution,
        }];
        repin(&resolved, &new_store()).await.expect("unchanged");
        std::fs::write(dir.path().join("a.md"), "be thorough\n").expect("a file");
        let error = repin(&resolved, &new_store())
            .await
            .expect_err("the tree moved");
        assert!(
            matches!(&error, PlanError::Changed(moved) if moved.iter().any(|d| d.path.as_str() == "instructions.workspace")),
            "{error}"
        );
    }
}
