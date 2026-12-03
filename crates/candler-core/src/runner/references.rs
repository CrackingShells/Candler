//! The references of a plan: each distinct reference pinned once through the plan's `PinStore`,
//! and the pins the planner swaps for the raw tables a cell holds.
//!
//! An experiment file's cells hold each reference as the table the author wrote, at a path that
//! takes one, whether the table is fixed or a factor level. The resolver pins what it resolves;
//! the cells do not pass through it, so [`pin_references`] pins the tables of the cells, through
//! the same store, the same location rule and the same refusals as `reference_pin@1`.

use std::path::Path;
use std::str::FromStr as _;
use std::sync::Arc;

use candler_schemas::execution::paths::INSTRUCTIONS_GLOBAL;
use candler_schemas::execution::{ExperimentFile, Reference, ReferencePin, takes_reference};
use candler_schemas::primitives::FieldPath;
use candler_schemas::values::{JsonValue, ResolvedValue, SourceEntry, ValueSource};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::resolve::layers::{FileValues, Resolution};
use crate::resolve::preflight::PreflightError;
use crate::resolve::reference::{PinError, PinStore, Pinned};
use crate::resolve::steps::ground_truth::GroundTruth;
use crate::resolve::steps::reference_pin::ReferenceRefusal;
use crate::runner::plan::{PlanError, differ};

/// A reference of a plan as the file wrote it, with the pin it gave and the absolute source it
/// was read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PinnedReference {
    /// The configuration path the table was first written at.
    path: FieldPath,
    /// The table as the experiment file wrote it, which a cell holds until it is pinned.
    written: Reference,
    /// The source after the location rule: absolute, or a URL left as written.
    source: String,
    /// What the source was pinned to.
    pin: ReferencePin,
}

impl PinnedReference {
    /// The reference as it was pinned: the written table with its absolute source.
    fn pinned(&self) -> Reference {
        let mut reference = self.written.clone(); // BORROW: the caller owns the reference
        reference.source.clone_from(&self.source);
        reference
    }
}

/// The references of a plan, each once, in the order the cells first hold them. The job spec
/// carries it, so the supervisor plans from the same pins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReferencePins(Vec<PinnedReference>);

impl ReferencePins {
    /// The pin of the reference `written`, as the file wrote it.
    #[must_use]
    pub(crate) fn pin_of(&self, written: &Reference) -> Option<&ReferencePin> {
        self.0
            .iter()
            .find(|held| held.written == *written)
            .map(|held| &held.pin)
    }

    /// Refuses a reference whose extraction holds the bytes of an evaluator-only input, as
    /// `ground_truth@1` refuses one the resolver pinned: the cells' references are pinned here,
    /// after the resolver, and would otherwise reach the agent unscanned.
    ///
    /// # Errors
    /// [`PlanError::GroundTruth`] naming each exposed file and where it sits, and
    /// [`PlanError::Pin`] when an extraction cannot be read.
    pub async fn refuse_ground_truth(
        &self,
        truth: &GroundTruth,
        store: &PinStore,
    ) -> Result<(), PlanError> {
        if truth.is_empty() {
            return Ok(());
        }
        let mut found = Vec::new();
        for held in &self.0 {
            let Some(pinned) = store.held(&held.pin) else {
                continue;
            };
            let place = format!("the reference at `{}`", held.path);
            found.extend(
                truth
                    .exposures_in(&place, &pinned)
                    .await
                    .map_err(PlanError::Pin)?,
            );
        }
        GroundTruth::refusal_of(&found)
            .map_or(Ok(()), |refusal| Err(PlanError::GroundTruth(refusal)))
    }

    /// Whether the plan holds no reference.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The references to pin again in another process: these, and the pins the resolutions hold
    /// whose source a `sources[]` entry names, which the retired `[treatment]` form gives.
    fn held(&self, levels: &[Resolution]) -> Vec<(FieldPath, Reference, ReferencePin)> {
        let mut found: Vec<(FieldPath, Reference, ReferencePin)> = self
            .0
            .iter()
            .map(|held| (held.path.clone(), held.pinned(), held.pin.clone())) // BORROW: the list owns its entries
            .collect();
        for level in levels {
            for value in &level.values {
                let Some(pin) = pin_at(value) else { continue };
                let Some(ValueSource::Derived {
                    from: Some(source), ..
                }) = level
                    .sources
                    .iter()
                    .find(|entry| entry.path() == value.path())
                    .map(SourceEntry::source)
                else {
                    continue;
                };
                let Some(reference) = pin_reference(source, &pin) else {
                    continue;
                };
                // a pin the file's references already gave is one extraction, not two: the
                // resolver's reading of a tag-only reference carries the commit as well
                if !found.iter().any(|(_, _, held)| *held == pin) {
                    found.push((value.path().clone(), reference, pin)); // BORROW: the list owns its entries
                }
            }
        }
        found
    }

    /// Pins each reference of the plan again, in the process that runs it, through `store`, and
    /// refuses a tree that is not the one the plan pinned: a runner never stages a tree other
    /// than the one its cells hold the pin of. `levels` are the resolutions of the job.
    ///
    /// # Errors
    /// [`PlanError::Changed`] listing each reference whose pin moved, and the errors of
    /// [`pin_references`] for a reference that cannot be read.
    pub(crate) async fn repin(
        &self,
        levels: &[Resolution],
        store: &PinStore,
    ) -> Result<(), PlanError> {
        let mut moved = Vec::new();
        for (path, reference, recorded) in self.held(levels) {
            let pinned = pin_once(store, &path, &reference).await?;
            moved.extend(differ(
                path.as_str(),
                Some(json!(recorded)),
                Some(json!(pinned.pin())),
            ));
        }
        if moved.is_empty() {
            Ok(())
        } else {
            Err(PlanError::Changed(moved))
        }
    }
}

/// The extraction of `pin`, the pin of the reference at `path` that a cell holds: the one the
/// store made when a plan pinned it, or, for a pin the plan no longer holds (a cell replayed as
/// it was stored, whose tag has moved since), the tree `source` gives at the pin's own commit.
/// Either way the tree is the one the pin names.
///
/// # Errors
/// [`PlanError::Changed`] when the tree `source` gives is not the pinned one, and the errors of
/// [`pin_references`] for a source that cannot be read.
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
        .and_then(|source| pin_reference(source, &at_commit))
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

/// The pin a resolved value holds at a path that takes a reference.
fn pin_at(value: &ResolvedValue) -> Option<ReferencePin> {
    if !takes_reference(value.path()) {
        return None;
    }
    serde_json::from_value(value.value()?.as_value().clone()).ok() // BORROW: .clone() hands the JSON to the deserializer
}

/// The reference a pin was made from, read at `source`: the path, tag and commit it names.
/// `Reference` has no constructor, so it is read from its own wire form.
fn pin_reference(source: &str, pin: &ReferencePin) -> Option<Reference> {
    let mut table = serde_json::Map::new();
    table.insert("source".to_owned(), json!(source)); // BORROW: the table owns its keys
    for (key, value) in [
        ("path", pin.path.as_ref().map(|path| json!(path))),
        ("tag", pin.tag.as_ref().map(|tag| json!(tag))),
        ("commit", pin.commit.as_ref().map(|commit| json!(commit))),
    ] {
        if let Some(value) = value {
            table.insert(key.to_owned(), value); // BORROW: the table owns its keys
        }
    }
    serde_json::from_value(Value::Object(table)).ok()
}

/// The references a cell value holds, each with the path it is at: the value itself at a path
/// that takes one, and each member of the table `instructions.global`, which a cell holds whole
/// and whose members are the references at `instructions.global.<harness>`. A member that is an
/// inline text is no reference.
pub(crate) fn references_in(path: &FieldPath, value: &Value) -> Vec<(FieldPath, Value)> {
    if takes_reference(path) {
        return vec![(path.clone(), value.clone())]; // BORROW: the caller owns the list
    }
    if path.as_str() != INSTRUCTIONS_GLOBAL {
        return Vec::new();
    }
    let Some(members) = value.as_object() else {
        return Vec::new();
    };
    members
        .iter()
        .filter_map(|(key, member)| {
            let at = FieldPath::from_str(&format!("{INSTRUCTIONS_GLOBAL}.{key}")).ok()?;
            (takes_reference(&at) && member.is_object()).then(|| (at, member.clone())) // BORROW: the caller owns the list
        })
        .collect()
}

/// `value` with each reference it holds (see [`references_in`]) replaced by what `swap` gives
/// for it; a reference `swap` gives nothing for stays as it is.
pub(crate) fn replace_in(
    path: &FieldPath,
    value: &Value,
    swap: &dyn Fn(&FieldPath, &Value) -> Option<Value>,
) -> Value {
    if takes_reference(path) {
        return swap(path, value).unwrap_or_else(|| value.clone()); // BORROW: the caller owns the value
    }
    let (true, Some(members)) = (path.as_str() == INSTRUCTIONS_GLOBAL, value.as_object()) else {
        return value.clone(); // BORROW: the caller owns the value
    };
    Value::Object(
        members
            .iter()
            .map(|(key, member)| {
                let swapped = FieldPath::from_str(&format!("{INSTRUCTIONS_GLOBAL}.{key}"))
                    .ok()
                    .filter(|at| takes_reference(at) && member.is_object())
                    .and_then(|at| swap(&at, member));
                // BORROW: the new table owns its keys and members
                (key.clone(), swapped.unwrap_or_else(|| member.clone()))
            })
            .collect(),
    )
}

/// The tables of `file`'s cells at paths that take a reference, each distinct one once, with the
/// path it was first written at.
fn written_references(file: &ExperimentFile) -> Vec<(FieldPath, Reference)> {
    let mut found: Vec<(FieldPath, Reference)> = Vec::new();
    for cell in file.cells() {
        for value in &cell {
            let Some(json) = value.value() else { continue };
            for (path, table) in references_in(value.path(), json.as_value()) {
                // EXPLICIT: a table that is no reference is refused by the schema's own check
                let Ok(written) = serde_json::from_value::<Reference>(table) else {
                    continue;
                };
                if !found.iter().any(|(_, held)| *held == written) {
                    found.push((path, written));
                }
            }
        }
    }
    found
}

/// Pins every reference of `file`'s cells through `store`, each distinct one once: the source is
/// read against `dir`, the directory of the experiment file, as `FileValues::relative_to` reads
/// every other location.
///
/// # Errors
/// [`PlanError::Reference`] for a source that is not a local directory, and [`PlanError::Pin`]
/// for a source, tag, commit or path that cannot be read.
pub async fn pin_references(
    file: &ExperimentFile,
    dir: &Path,
    store: &PinStore,
) -> Result<ReferencePins, PlanError> {
    let mut pins = Vec::new();
    for (path, written) in written_references(file) {
        let table = JsonValue::new(json!(written)).map_err(failed)?;
        // BORROW: the values own the path
        let located = FileValues::new(vec![(path.clone(), table)])
            .relative_to(dir)
            .map_err(failed)?;
        let reference: Reference = located
            .values
            .into_iter()
            .next()
            .and_then(|(_, value)| serde_json::from_value(value.as_value().clone()).ok()) // BORROW: .clone() hands the JSON to the deserializer
            .ok_or_else(|| failed("the reference moved out of its path"))?;
        let pinned = pin_once(store, &path, &reference).await?;
        pins.push(PinnedReference {
            path,
            written,
            source: reference.source,
            pin: pinned.pin().clone(), // BORROW: the list owns the pin
        });
    }
    Ok(ReferencePins(pins))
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

    fn git(dir: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    /// Guards: a tag-only reference the file fixes, which the resolver also pinned (with the
    /// commit the tag names), is one reference to pin again in the supervisor, not two: the tree
    /// is extracted once.
    /// Oracle: one repository, one tag and one resolution of the same pin; `held` lists one
    /// reference.
    /// Bite: dedupe on the reference as rebuilt (tag and commit) and not on the pin, and the list
    /// holds two.
    #[tokio::test]
    async fn a_pin_the_resolver_also_made_is_pinned_again_once() {
        let repo = tempfile::tempdir().expect("a temp dir");
        std::fs::create_dir_all(repo.path().join("s")).expect("a directory");
        std::fs::write(repo.path().join("s/SKILL.md"), "# skill\n").expect("a file");
        git(repo.path(), &["init", "-q"]);
        git(repo.path(), &["add", "."]);
        git(repo.path(), &["commit", "-q", "-m", "skill"]);
        git(repo.path(), &["tag", "v1"]);
        let source = repo.path().display().to_string();
        let file = ExperimentFile::from_toml_str(&format!(
            "schema = \"experiment/1\"\nreplicates = 1\n\n[fixed]\n\"skills.x\" = {{source = \"{source}\", path = \"s\", tag = \"v1\"}}\n\n[budget.per_run]\nwall_s = 5\n\n[harness]\nname = \"claude-code\"\n\n[treatment]\nname = \"t\"\n"
        ))
        .expect("an experiment file");
        // TRAIT_OBJECT: the supervisor reports to no job
        let sink: Arc<dyn EventSink> = Arc::new(Silent);
        let store = PinStore::new(Arc::new(Supervisor::new(sink)));
        let pins = pin_references(&file, repo.path(), &store)
            .await
            .expect("pinned");
        let pin = pins.0.first().expect("one reference").pin.clone();
        let resolution: Resolution = serde_json::from_value(json!({
            "values": [{"path": "skills.x", "value": pin}],
            "settings": [],
            "sources": [{"path": "skills.x", "source": {"kind": "derived", "step": "reference_pin@1", "from": source}}],
            "preflight": [],
        }))
        .expect("a resolution");
        assert_eq!(pins.held(&[resolution]).len(), 1);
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
        let file = ExperimentFile::from_toml_str(
            "schema = \"experiment/1\"\nreplicates = 1\n\n[fixed]\n\"instructions.workspace\" = {source = \".\", path = \"a.md\"}\n\n[budget.per_run]\nwall_s = 5\n\n[harness]\nname = \"claude-code\"\n\n[treatment]\nname = \"t\"\n",
        )
        .expect("an experiment file");
        let new_store = || {
            // TRAIT_OBJECT: the supervisor reports to no job
            let sink: Arc<dyn EventSink> = Arc::new(Silent);
            PinStore::new(Arc::new(Supervisor::new(sink)))
        };
        let pins = pin_references(&file, dir.path(), &new_store())
            .await
            .expect("pinned");
        pins.repin(&[], &new_store()).await.expect("unchanged");
        std::fs::write(dir.path().join("a.md"), "be thorough\n").expect("a file");
        let error = pins
            .repin(&[], &new_store())
            .await
            .expect_err("the tree moved");
        assert!(
            matches!(&error, PlanError::Changed(moved) if moved.iter().any(|d| d.path.as_str() == "instructions.workspace")),
            "{error}"
        );
    }
}
