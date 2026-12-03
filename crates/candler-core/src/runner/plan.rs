//! Planning the runs of a job: which cells run, with which attempt, and which are already sealed.
//!
//! A plan never removes or renames a run directory. An attempt that never reached `run.done` is
//! sealed as `invalid(interrupted)` and stays; the next attempt takes the next number. A cell that
//! has stored runs is replayed from the stored `Comparable`, never rebuilt from the current files.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use candler_harness::agent_config::{self, names_another_harness};
use candler_harness::driver::{DriverError, HarnessDriver, Target};
use candler_harness::spec::{AgentSetting, Cell};

use candler_schemas::distinct::first_clash;
use candler_schemas::execution::check_replicates;
use candler_schemas::execution::{
    Comparable, Deviation, ExecutionError, ExperimentFile, Factor, Integrity, Level, Reference,
    ReferencePin, RunManifest, SecretPresence, TreatmentRef, experiment_digest, takes_reference,
};
use candler_schemas::field_path;
use candler_schemas::primitives::{Digest, FieldPath, JobId, RunKey, SecretName};
use candler_schemas::refusal::pointer_of;
use candler_schemas::values::{JsonValue, ResolvedValue, SourceEntry, ValueSource};
use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;
use serde_json::Value;

use crate::jobs::dir::JobDir;
use crate::jobs::lock::{JobLock, LockState};
use crate::resolve::layers::{Resolution, is_setting};
use crate::resolve::paths::refuse_unanswered;
use crate::resolve::preflight::PreflightError;
use crate::resolve::reference::PinStore;
use crate::resolve::steps::egress::{self, EgressRefusal};
use crate::resolve::steps::ground_truth::GroundTruthRefusal;
use crate::resolve::steps::plugin_environment::{plugin_egress, unite_egress};
use crate::resolve::steps::reference_pin::ReferenceRefusal;
use crate::resolve::steps::session::{self, SessionRefusal};
use crate::runner::order::{run_order, seed_of};
use crate::runner::references::{ReferencePins, references_in, replace_in};
use crate::store::Store;
use candler_schemas::execution::paths::{
    self, HARNESS, HARNESS_VERSION, ISOLATION_IMAGE, SECRETS, TREATMENT,
};

/// The digest of a cell.
pub type CellId = Digest;

/// What planning reads.
#[derive(Clone)]
pub struct PlanCtx {
    /// The store.
    pub store: Store,
    /// The path of the experiment's lock file; the caller derives it from the experiment.
    pub experiment_lock: PathBuf,
    /// The secrets that are present now, by name; the caller fills it from the secret resolution
    /// it already does for the gateway token.
    pub secrets_present: BTreeSet<SecretName>,
    /// The harness's driver, which settles whether a cell may run a session and refuses a setting
    /// it cannot honour; `None` when the caller has none, and both are then left unchecked.
    // TRAIT_OBJECT: the binary selects the driver at runtime
    pub driver: Option<Arc<dyn HarnessDriver>>,
    /// The workspace path of each file the agent's declared inputs mount, with a name for the
    /// input it comes from, which a refusal quotes. The workspace instruction text must not
    /// collide with one of them.
    pub input_targets: Vec<(String, String)>,
}

/// Whether a forced plan may accept a differing re-check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Force {
    /// A difference refuses the plan.
    No,
    /// A difference is accepted and recorded as a deviation.
    Yes,
}

/// One run to start.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RunPlan {
    /// The run's key: the cell, the replicate and the attempt.
    pub key: RunKey,
    /// The cell.
    pub cell: CellId,
    /// The comparable record a sealed run of the cell stored, when there is one.
    pub stored: Option<Comparable>,
    /// The attempt number.
    pub attempt: u32,
    /// The deviations a forced plan accepted.
    pub deviations: Vec<Deviation>,
}

/// Whether planning takes the experiment lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlanMode {
    /// Keeps no lock and writes nothing: `candler run` plans this way before it detaches, so a
    /// refusal reaches the terminal. A held lock is still refused, by trying it and letting go.
    Check,
    /// Takes the experiment lock and returns it in the outcome; the supervisor plans this way.
    Hold,
}

/// The lock on an experiment, released when it drops. When the plan resumes a stored group under
/// another digest than the fresh one, the group's lock is held with it and released with it.
#[derive(Debug)]
pub struct ExperimentLock {
    path: PathBuf,
    // The descriptor holds the lock; dropping it releases it.
    _file: File,
    // The descriptor of the stored group's lock file, when the plan resumes such a group.
    _group: Option<File>,
}

impl ExperimentLock {
    /// Holds the stored group's lock file with this lock.
    fn with_group(self, group: File) -> Self {
        Self {
            _group: Some(group),
            ..self
        }
    }

    /// The lock file's path.
    #[must_use]
    pub fn path<'a>(&'a self) -> &'a Path {
        self.path.as_path()
    }
}

/// What planning decided.
#[derive(Debug)]
pub struct PlanOutcome {
    /// The runs to start.
    pub plans: Vec<RunPlan>,
    /// The runs that were already sealed and are skipped.
    pub sealed: Vec<RunKey>,
    /// The experiment lock, held under [`PlanMode::Hold`] and `None` under [`PlanMode::Check`].
    pub lock: Option<ExperimentLock>,
    /// The experiment's digest: the stored group's when a past experiment answers, else the one
    /// [`experiment_of`] gives.
    pub experiment: Digest,
    /// The cell each plan runs as the current files and resolution build it, by the plan's cell.
    pub fresh: BTreeMap<CellId, Comparable>,
    /// The cells whose `runner.idle_s` is the session rule's default, derived for the cell, by
    /// the cell's id as in [`PlanOutcome::fresh`].
    pub idle_derived: BTreeSet<CellId>,
}

/// The digest of the experiment `file` makes under `levels`, from its fresh cells.
///
/// # Errors
/// [`PlanError::Cell`] when a cell cannot be built, a treatment level has no resolution, or two
/// levels resolve to one treatment reference.
pub fn experiment_of<'a>(
    file: &ExperimentFile,
    levels: impl Into<Levels<'a>>,
) -> Result<Digest, PlanError> {
    let cells = fresh_cells(file, &levels.into(), None)?;
    let digests: Vec<Digest> = cells.iter().map(|cell| cell.comparable.digest()).collect();
    // BORROW: explicit .as_slice() instead of Deref coercion
    Ok(experiment_digest(digests.as_slice()))
}

/// Builds every cell of `file` under `levels` and has `driver` check each one, so a value a cell
/// cannot hold (an absolute path, a malformed MCP server, a setting the harness cannot honour) is
/// refused before any run.
///
/// # Errors
/// The [`PlanError`] of the first cell that cannot be built or that the driver refuses.
pub fn check_cells<'a>(
    file: &ExperimentFile,
    levels: impl Into<Levels<'a>>,
    driver: &dyn HarnessDriver, // TRAIT_OBJECT: the registry's driver, selected at run time
) -> Result<(), PlanError> {
    let levels = levels.into();
    levels.replicates(file)?;
    fresh_cells(file, &levels, Some(driver)).map(drop)
}

/// A deviation as `path {stored: <value>, observed: <value>}`, for a message; a value that was
/// not recorded reads `absent`. A deviation holds names and digests, never a secret.
fn describe(deviation: &Deviation) -> String {
    let text = |value: &Option<JsonValue>| {
        value
            .as_ref()
            .map_or_else(|| "absent".to_owned(), |json| json.as_value().to_string()) // BORROW: owned text for the message
    };
    format!(
        "{} {{stored: {}, observed: {}}}",
        deviation.path,
        text(&deviation.stored),
        text(&deviation.observed)
    )
}

/// The deviations of a list, for a message.
fn describe_all(deviations: &[Deviation]) -> String {
    deviations
        .iter()
        .map(describe)
        .collect::<Vec<_>>()
        .join("; ")
}

/// Why planning failed.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PlanError {
    /// Two names of one root map to one deviation path, so a deviation there would be ambiguous.
    #[error("the names {first} and {second} both map to one deviation path")]
    NameCollision {
        /// The first name.
        first: String,
        /// The second name.
        second: String,
    },
    /// Another supervisor holds the experiment, or a job that owns an unfinished attempt is alive.
    #[error("the experiment is held by another supervisor")]
    ExperimentLocked,
    /// A reference names a source that is not a local directory.
    #[error(transparent)]
    Reference(#[from] ReferenceRefusal),
    /// A reference holds the bytes of an evaluator-only input.
    #[error(transparent)]
    GroundTruth(#[from] GroundTruthRefusal),
    /// A reference cannot be pinned: its source, tag, commit or path cannot be read.
    #[error(transparent)]
    Pin(PreflightError),
    /// A reference sits at a path the harness lays out nowhere, or as the other kind of tree than
    /// the layout makes of it.
    #[error("the reference at `{path}` cannot be laid out for {harness}: {why}")]
    ReferenceNotLaidOut {
        /// The configuration path of the reference.
        path: String,
        /// The harness that lays nothing out there.
        harness: String,
        /// What the layout says.
        why: String,
    },
    /// A re-checked fact differs from the stored cell and the plan was not forced.
    #[error("a re-checked fact differs from the stored cell: {}", describe_all(.0))]
    Changed(Vec<Deviation>),
    /// Some cells of a past experiment answer cells of this one and others answer none, so the
    /// past experiment cannot be replayed.
    #[error(
        "the past experiment {experiment} has stored cells no cell of this experiment answers: {}",
        cells.join(", ")
    )]
    StoredCellUnknown {
        /// The digest of the past experiment.
        experiment: String,
        /// The digests of its stored cells that no cell of this experiment answers.
        cells: Vec<String>,
    },
    /// Two stored cells both answer one cell of the experiment, or two past experiments both
    /// match it, so none can be replayed; one stored cell that answers two cells names itself
    /// twice.
    #[error("the stored cells {first} and {second} both answer one cell of the experiment")]
    StoredCellAmbiguous {
        /// The digest of the first stored cell.
        first: String,
        /// The digest of the second stored cell.
        second: String,
    },
    /// The highest attempt of a cell and replicate is `u32::MAX`, so no next attempt exists.
    #[error("replicate {replicate} of the cell {cell} has no attempt number left")]
    AttemptOverflow {
        /// The digest of the cell.
        cell: String,
        /// The replicate.
        replicate: u32,
    },
    /// A cell's session settings are refused: the mode or the idle is not valid, the idle is set
    /// without session mode, or the driver cannot run a session.
    #[error(transparent)]
    Session(#[from] SessionRefusal),
    /// A cell's egress allowlist is not valid, or is set on a cell whose network is `bridge`.
    #[error(transparent)]
    Egress(#[from] EgressRefusal),
    /// The harness's driver cannot honour a value of a cell.
    #[error(transparent)]
    Driver(#[from] DriverError),
    /// A factor of the experiment varies a setting, which no cell can vary.
    #[error("the setting {path} cannot be a factor; write it in [fixed]")]
    SettingAsFactor {
        /// The path of the setting the factor varies.
        path: String,
    },
    /// The count of replicates is not a count the runner can run.
    #[error("{source}")]
    Replicates {
        /// Why the count is refused.
        #[source]
        source: ExecutionError,
    },
    /// The setting `replicates` that the experiment file's `[fixed]` gives differs from the file's
    /// own `replicates`.
    #[error("replicates is {fixed} in [fixed] and {file} in the experiment file; write it once")]
    ReplicatesConflict {
        /// The count `[fixed]` gives.
        fixed: u32,
        /// The count the file's own `replicates` gives.
        file: u32,
    },
    /// A cell of the experiment cannot be built from the resolution.
    #[error("a cell cannot be built: {source}")]
    Cell {
        /// What the cell builder said.
        #[source]
        source: ExecutionError,
    },
    /// The store could not be read or sealed.
    #[error("the store failed: {detail}")]
    Store {
        /// What failed.
        detail: String,
    },
    /// The experiment lock could not be tried.
    #[error("the experiment lock failed: {detail}")]
    Lock {
        /// What failed.
        detail: String,
    },
}

/// Wraps a store failure.
fn store_error(error: impl std::fmt::Display) -> PlanError {
    PlanError::Store {
        detail: error.to_string(),
    }
}

/// Wraps a lock failure.
fn lock_error(path: &Path, error: impl std::fmt::Display) -> PlanError {
    PlanError::Lock {
        detail: format!("{}: {error}", path.display()),
    }
}

/// Takes the experiment lock without waiting.
fn take_lock(path: &Path) -> Result<ExperimentLock, PlanError> {
    let file = lock_file(path)?;
    Ok(ExperimentLock {
        path: path.to_path_buf(),
        _file: file,
        _group: None,
    })
}

/// Opens the lock file at `path` and takes its lock without waiting.
fn lock_file(path: &Path) -> Result<File, PlanError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| lock_error(parent, e))?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| lock_error(path, e))?;
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(file),
        Err(Errno::WOULDBLOCK) => Err(PlanError::ExperimentLocked),
        Err(error) => Err(lock_error(path, error)),
    }
}

/// Tries the lock and lets go at once; a lock file that is not there is not held, and none is
/// created.
fn probe_lock(path: &Path) -> Result<(), PlanError> {
    let file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(lock_error(path, error)),
    };
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(()),
        Err(Errno::WOULDBLOCK) => Err(PlanError::ExperimentLocked),
        Err(error) => Err(lock_error(path, error)),
    }
}

/// One resolution per distinct treatment level of an experiment, in the order the file declares
/// the levels. A file with at most one treatment level holds one resolution.
#[derive(Debug, Clone)]
pub struct Levels<'a> {
    /// The resolution of each level, first level first.
    resolutions: Vec<&'a Resolution>,
    /// The pins of the references the cells hold, and the store that extracted them.
    references: Option<(&'a ReferencePins, &'a PinStore)>,
}

impl<'a> From<&'a Resolution> for Levels<'a> {
    fn from(resolution: &'a Resolution) -> Self {
        Self {
            resolutions: vec![resolution],
            references: None,
        }
    }
}

impl<'a> From<&'a [Resolution]> for Levels<'a> {
    fn from(resolutions: &'a [Resolution]) -> Self {
        Self {
            resolutions: resolutions.iter().collect(),
            references: None,
        }
    }
}

impl<'a> Levels<'a> {
    /// The levels with the pins of the references the cells hold: a cell then holds each
    /// reference as its pin, and `store` says what each pin extracted.
    #[must_use]
    pub const fn with_references(mut self, pins: &'a ReferencePins, store: &'a PinStore) -> Self {
        self.references = Some((pins, store));
        self
    }

    /// `value` with the pin in place of each reference table it holds, when the pins know it.
    fn pinned(&self, value: ResolvedValue) -> ResolvedValue {
        let Some((pins, _)) = self.references else {
            return value;
        };
        let Some(json) = value.value() else {
            return value;
        };
        let swap = |_: &FieldPath, table: &Value| {
            // BORROW: .clone() hands the JSON to the deserializer
            let written = serde_json::from_value::<Reference>(table.clone()).ok()?;
            Some(serde_json::json!(pins.pin_of(&written)?))
        };
        let swapped = replace_in(value.path(), json.as_value(), &swap);
        JsonValue::new(swapped).map_or(value.clone(), |held| {
            ResolvedValue::recorded(value.path().clone(), held) // BORROW: the cell owns its path
        })
    }

    /// The resolution of the level at `index`, if there is one.
    fn get(&self, index: usize) -> Option<&'a Resolution> {
        self.resolutions.get(index).copied()
    }

    /// The replicates of each cell: the setting `replicates` of the first level when the
    /// resolution holds one, else `file`'s own count. A setting is no part of a cell, so the
    /// levels agree on it. A setting that is no count, or that the file's `[fixed]` gives and
    /// differs from the file's own count, is refused.
    ///
    /// # Errors
    /// [`PlanError::Replicates`] when the setting is not a whole count from 1 to 4294967295, and
    /// [`PlanError::ReplicatesConflict`] when `[fixed]` and the file's own count differ.
    fn replicates(&self, file: &ExperimentFile) -> Result<u32, PlanError> {
        let Some(resolution) = self.get(0) else {
            return Ok(file.replicates());
        };
        let Some(setting) = resolution
            .settings
            .iter()
            .find(|setting| setting.path().as_str() == "replicates")
        // BORROW: explicit .as_str()
        else {
            return Ok(file.replicates());
        };
        let count = setting
            .value()
            .and_then(|value| value.as_value().as_u64())
            .ok_or(PlanError::Replicates {
                source: ExecutionError::ReplicatesNotCount,
            })?;
        let count = check_replicates(count).map_err(|source| PlanError::Replicates { source })?;
        let from_file = resolution.sources.iter().any(|entry| {
            entry.path() == setting.path() && matches!(entry.source(), ValueSource::ExperimentFile)
        });
        if from_file && count != file.replicates() {
            return Err(PlanError::ReplicatesConflict {
                fixed: count,
                file: file.replicates(),
            });
        }
        Ok(count)
    }
}

/// The fields of a treatment, which a table level of the treatment factor may fill.
pub const TREATMENT_FIELDS: [&str; 4] = ["name", "tag", "commit", "source"];

/// The distinct treatment levels of `file`, in declared order: a value level is itself, and a
/// table level is the treatment its fields fold to.
#[must_use]
pub fn treatment_levels(file: &ExperimentFile) -> Vec<Value> {
    let mut distinct: Vec<Value> = Vec::new();
    for factor in file
        .factors()
        .iter()
        .filter(|factor| factor.path.as_str() == TREATMENT_FACTOR)
    {
        for level in &factor.levels {
            let value = match level {
                // BORROW: .clone() gives the list its own copy of the level
                Level::Value(value) => value.as_value().clone(),
                // BORROW: .clone() gives the list its own copy of the level
                Level::Fill(table) => Value::Object(table.clone()),
                _ => continue, // EXPLICIT: a level of another kind names no treatment
            };
            if !distinct.contains(&value) {
                distinct.push(value);
            }
        }
    }
    distinct
}

/// Whether `path` is a field of the treatment a table level fills: a leaf of the setting
/// `request.treatment`, which names the cell's treatment and is no value of it.
fn is_treatment_leaf(path: &FieldPath) -> bool {
    path.as_str()
        .strip_prefix(TREATMENT_FACTOR)
        .is_some_and(|rest| rest.starts_with('.'))
}

/// The treatment level a cell holds: the value at the factor's path, or the table its leaves fill.
fn level_of_cell(cell: &[ResolvedValue]) -> Option<Value> {
    let held = cell
        .iter()
        .find(|value| value.path().as_str() == TREATMENT_FACTOR)
        .and_then(ResolvedValue::value);
    if let Some(value) = held {
        return Some(value.as_value().clone()); // BORROW: .clone() hands the level on
    }
    let prefix = format!("{TREATMENT_FACTOR}.");
    let table: serde_json::Map<String, Value> = cell
        .iter()
        .filter_map(|value| {
            let key = value.path().as_str().strip_prefix(prefix.as_str())?;
            // BORROW: .to_owned() and .clone() give the table its own keys and values
            Some((key.to_owned(), value.value()?.as_value().clone()))
        })
        .collect();
    (!table.is_empty()).then_some(Value::Object(table))
}

/// The treatment reference a resolution gives its cells: the typed `treatment` root, which the
/// cell digest hashes.
fn reference_of(resolution: &Resolution) -> Option<TreatmentRef> {
    resolution
        .values
        .iter()
        .find(|value| value.path().as_str() == TREATMENT)
        .and_then(ResolvedValue::value)
        // BORROW: .clone() hands the JSON to the deserializer, which takes it by value
        .and_then(|value| serde_json::from_value(value.as_value().clone()).ok())
}

/// The plan error for two treatment levels that resolve to one treatment reference.
fn equal_levels(first: &Value, second: &Value) -> PlanError {
    PlanError::Cell {
        source: ExecutionError::Document {
            detail: format!(
                "the treatment levels {first} and {second} resolve to one treatment reference, \
                 so their cells would be one"
            ),
            path: String::from("/factors"),
        },
    }
}

/// The plan error for a treatment level that has no resolution.
fn unresolved_level(level: &str) -> PlanError {
    PlanError::Cell {
        source: ExecutionError::Document {
            detail: format!("the treatment level {level} has no resolution"),
            path: String::from("/factors"),
        },
    }
}

/// The plan error for two levels of one factor whose references pin to one content.
fn equal_references(path: &FieldPath, first: &Value, second: &Value) -> PlanError {
    PlanError::Cell {
        source: ExecutionError::Document {
            detail: format!(
                "the levels {first} and {second} of `{path}` pin to one reference, so their cells \
                 would be one"
            ),
            path: String::from("/factors"),
        },
    }
}

/// Refuses a factor of references two of whose levels give one pin, as two treatment levels with
/// one reference are refused.
///
/// # Errors
/// [`PlanError::Cell`] naming the factor and the two levels.
fn refuse_equal_references(file: &ExperimentFile, levels: &Levels<'_>) -> Result<(), PlanError> {
    let Some((pins, _)) = levels.references else {
        return Ok(());
    };
    for factor in file.factors() {
        // each reference a level holds, by the path it is at: the level's own value at a path
        // that takes one, the members of the table `instructions.global` below it
        let mut seen: Vec<(FieldPath, &ReferencePin, Value)> = Vec::new();
        for level in &factor.levels {
            let table = match level {
                Level::Value(value) => value.as_value().clone(), // BORROW: the list owns its levels
                Level::Fill(table) => Value::Object(table.clone()), // BORROW: the list owns its levels
                _ => continue, // EXPLICIT: a level of another kind holds no reference
            };
            for (path, held) in references_in(&factor.path, &table) {
                let Some(pin) = serde_json::from_value::<Reference>(held)
                    .ok()
                    .and_then(|written| pins.pin_of(&written))
                else {
                    continue;
                };
                if let Some((_, _, first)) = seen
                    .iter()
                    .find(|(at, held, _)| *at == path && *held == pin)
                {
                    return Err(equal_references(&factor.path, first, &table));
                }
                seen.push((path, pin, table.clone())); // BORROW: the list owns the level
            }
        }
    }
    Ok(())
}

/// Refuses a reference the harness cannot lay out: at a path it lays out nowhere (unless the path
/// holds another harness's instruction text, which is unused), or as the other kind of tree than
/// its layout makes of it. `store` says whether a pin extracted a directory or a file; without
/// one only the path is checked.
///
/// # Errors
/// [`PlanError::ReferenceNotLaidOut`] naming the path and what the layout says.
fn refuse_unlaid(
    driver: &dyn HarnessDriver, // TRAIT_OBJECT: the registry's driver, selected at run time
    values: &[ResolvedValue],
    store: Option<&PinStore>,
) -> Result<(), PlanError> {
    let harness = driver.id().to_string(); // BORROW: .to_string() gives owned text
    let held = values.iter().filter_map(|value| {
        value
            .value()
            .map(|json| references_in(value.path(), json.as_value()))
    });
    for (path, table) in held.flatten() {
        let path = &path;
        let refuse = |why: &str| PlanError::ReferenceNotLaidOut {
            path: path.to_string(),   // BORROW: .to_string() gives owned text
            harness: harness.clone(), // BORROW: the error owns the harness name
            why: why.to_owned(),      // BORROW: the error owns the reason
        };
        let Ok(pin) = serde_json::from_value::<ReferencePin>(table) else {
            // an inline text is an instruction; at a skill's path a value that is no reference
            // is a skill that would be dropped
            if matches!(driver.layout(path), Some(Target::Dir { .. })) {
                return Err(refuse(
                    "a skill is a reference: give a table with a `source`",
                ));
            }
            continue;
        };
        let Some(target) = driver.layout(path) else {
            if names_another_harness(path, harness.as_str()) {
                continue;
            }
            return Err(refuse("the harness lays out no reference there"));
        };
        let Some(is_dir) = store
            .and_then(|held| held.held(&pin))
            .map(|pinned| pinned.root().is_dir())
        else {
            continue;
        };
        if is_dir && matches!(target, Target::File { .. }) {
            return Err(refuse(
                "a directory cannot be laid out as a file: name the file",
            ));
        }
        if !is_dir && matches!(target, Target::Dir { .. }) {
            return Err(refuse(
                "a file cannot be laid out as a directory: name the directory",
            ));
        }
    }
    Ok(())
}

/// A cell of the experiment under the fresh resolution of its treatment level.
struct FreshCell<'r> {
    /// The resolution of the cell's treatment level.
    resolution: &'r Resolution,
    /// The paths the experiment file or an explicit argument sets in the cell.
    declared: Vec<FieldPath>,
    /// The cell built from the effective values and everything else the resolution holds.
    comparable: Comparable,
    /// Whether the session rule derived the cell's `runner.idle_s`.
    idle_derived: bool,
}

/// Reports whether two paths are the same or one lies below the other.
fn overlaps(first: &FieldPath, second: &FieldPath) -> bool {
    first.starts_with(second) || second.starts_with(first)
}

/// The one setting a factor may vary: the treatment, which resolves into the hashed typed root
/// `treatment`.
const TREATMENT_FACTOR: &str = paths::REQUEST_TREATMENT;

/// The path of the first setting a factor varies: its own path when a value level sets it and that
/// is a setting other than [`TREATMENT_FACTOR`], or a leaf that a table level fills when that is a
/// setting.
fn setting_of_factor(factor: &Factor) -> Option<String> {
    factor.levels.iter().find_map(|level| {
        if let Level::Fill(table) = level {
            if factor.path.as_str() == TREATMENT_FACTOR {
                // a treatment table fills the fields of one treatment, and no other leaf
                table
                    .iter()
                    .find(|(key, value)| {
                        !TREATMENT_FIELDS.contains(&key.as_str()) || value.is_object()
                    })
                    .map(|(key, _)| format!("{TREATMENT_FACTOR}.{key}"))
            } else {
                setting_in(factor.path.as_str(), table)
            }
        } else {
            (is_setting(&factor.path) && factor.path.as_str() != TREATMENT_FACTOR) // BORROW: the path's text
                .then(|| factor.path.to_string())
        }
    })
}

/// The path of the first leaf below `prefix` in `table` that is a setting. A leaf is any value
/// that is not a table.
fn setting_in(prefix: &str, table: &serde_json::Map<String, Value>) -> Option<String> {
    table.iter().find_map(|(key, value)| {
        let path = format!("{prefix}.{key}");
        if let Value::Object(inner) = value {
            setting_in(path.as_str(), inner)
        } else {
            path.parse::<FieldPath>()
                .ok()
                .filter(is_setting)
                .map(|_| path)
        }
    })
}

/// The values of `values` with `codemode` written for each server of `mcp.servers` that does not
/// set it, as the value [`McpServer`](candler_schemas::servers::McpServer) reads: the cell records
/// what Candler installs, so a server that leaves `codemode` out and one that sets it to `false`
/// are one cell.
///
/// # Errors
/// [`PlanError::Driver`] when the reader of `mcp.servers` refuses an entry, or a server key is no
/// field-path segment and so cannot hold a value.
fn fill_codemode(values: &mut Vec<ResolvedValue>) -> Result<(), PlanError> {
    let Some(servers) = candler_harness::mcp::by_key(&Cell::new(values.as_slice()))? else {
        return Ok(());
    };
    for (key, server) in servers {
        let path = format!("{}.{key}.codemode", candler_harness::mcp::SERVERS)
            .parse::<FieldPath>()
            .map_err(|error| DriverError::InvalidValue {
                path: field_path!("mcp.servers"),
                detail: format!("the key `{key}` {error}"),
            })?;
        if values.iter().any(|held| *held.path() == path) {
            continue;
        }
        let held =
            JsonValue::new(Value::Bool(server.codemode)).map_err(|error| PlanError::Cell {
                source: error.into(),
            })?;
        values.push(ResolvedValue::recorded(path, held));
    }
    Ok(())
}

/// Builds every cell of `file`, each under the resolution of its treatment level. A path the file
/// writes that [`is_setting`] names is a setting of the run, which the resolution holds, and no
/// value of a cell; the treatment level reaches the cell through its resolution.
///
/// # Errors
/// [`PlanError::SettingAsFactor`] when a factor of `file` varies a setting, [`PlanError::Cell`]
/// when a cell cannot be built or a treatment level has no resolution, [`PlanError::Session`] when a cell breaks the session rule,
/// [`PlanError::Egress`] when its egress allowlist is refused, and
/// [`PlanError::Driver`] when the driver cannot honour a value of a settled cell.
fn fresh_cells<'r>(
    file: &ExperimentFile,
    levels: &Levels<'r>,
    driver: Option<&dyn HarnessDriver>,
) -> Result<Vec<FreshCell<'r>>, PlanError> {
    let session_capable =
        driver.map(|driver| !driver.answer(AgentSetting::SessionMode).is_refused());
    if let Some(path) = file.factors().iter().find_map(setting_of_factor) {
        return Err(PlanError::SettingAsFactor { path });
    }
    let declared_levels = treatment_levels(file);
    for (index, level) in declared_levels.iter().enumerate() {
        if levels.get(index).is_none() {
            return Err(unresolved_level(level.to_string().as_str()));
        }
    }
    for (later, second) in declared_levels.iter().enumerate().skip(1) {
        let Some(held) = levels.get(later).and_then(reference_of) else {
            continue;
        };
        for (earlier, first) in declared_levels.iter().enumerate().take(later) {
            if levels.get(earlier).and_then(reference_of).as_ref() == Some(&held) {
                return Err(equal_levels(first, second));
            }
        }
    }
    refuse_equal_references(file, levels)?;
    let egress_path = paths::ISOLATION_EGRESS
        .parse::<FieldPath>()
        .map_err(|error| PlanError::Cell {
            source: error.into(),
        })?;
    let mut cells = Vec::new();
    for cell in file.cells() {
        let index = level_of_cell(&cell)
            .and_then(|level| {
                declared_levels
                    .iter()
                    .position(|declared| *declared == level)
            })
            .unwrap_or(0);
        let resolution = levels
            .get(index)
            .ok_or_else(|| unresolved_level("treatment"))?;
        let explicit: Vec<&FieldPath> = resolution
            .sources
            .iter()
            .filter(|entry| matches!(entry.source(), ValueSource::ExplicitArgument))
            .map(SourceEntry::path)
            .collect();
        let is_explicit = |path: &FieldPath| explicit.iter().any(|own| overlaps(own, path));
        let effective: Vec<ResolvedValue> = cell
            .into_iter()
            .filter(|value| {
                !is_explicit(value.path())
                    && !is_setting(value.path())
                    && !is_treatment_leaf(value.path())
            })
            .map(|value| levels.pinned(value))
            .collect();
        let mut values: Vec<ResolvedValue> = resolution
            .values
            .iter()
            .filter(|value| {
                is_explicit(value.path())
                    || !effective
                        .iter()
                        .any(|own| overlaps(own.path(), value.path()))
            })
            // BORROW: .cloned() gives the cell its own values
            .cloned()
            .collect();
        // BORROW: .cloned() gives the cell its own values
        values.extend(effective.iter().cloned());
        let derived_idle = {
            let at = |path: &str| {
                values
                    .iter()
                    .find(|value| value.path().as_str() == path)
                    .and_then(ResolvedValue::value)
                    .map(JsonValue::as_value)
            };
            let settled = session::settle(
                at(paths::RUNNER_MODE),
                at(paths::RUNNER_IDLE_S),
                session_capable,
            )?;
            settled.derive_idle
        };
        if derived_idle {
            let (path, value) = session::default_idle().map_err(|error| {
                PlanError::Session(SessionRefusal::Refused {
                    check: String::from(session::STEP_NAME),
                    detail: error.to_string(),
                })
            })?;
            values.push(ResolvedValue::recorded(path, value));
        }
        fill_codemode(&mut values)?;
        let canonical = {
            let at = |path: &str| {
                values
                    .iter()
                    .find(|value| value.path().as_str() == path)
                    .and_then(ResolvedValue::value)
                    .map(JsonValue::as_value)
            };
            let united = unite_egress(
                plugin_egress(resolution.preflight.as_slice()),
                at(paths::ISOLATION_EGRESS),
            ); // BORROW: explicit .as_slice()
            egress::settle(united.as_ref(), at(paths::ISOLATION_NETWORK))?
        };
        values.retain(|held| *held.path() != egress_path);
        if let Some(entries) = canonical {
            let value = egress::canonical_value(&entries).map_err(|error| PlanError::Cell {
                source: error.into(),
            })?;
            // BORROW: .clone() gives each cell its own copy of the path
            values.push(ResolvedValue::recorded(egress_path.clone(), value));
        }
        // BORROW: explicit .as_slice() instead of Deref coercion
        let comparable = Comparable::from_resolved(values.as_slice())
            .map_err(|source| PlanError::Cell { source })?;
        let mut declared: Vec<FieldPath> = effective
            .iter()
            .map(|value| value.path().clone()) // BORROW: the cell owns its declared paths
            .collect();
        declared.extend(
            resolution
                .values
                .iter()
                .filter(|value| is_explicit(value.path()))
                .map(|value| value.path().clone()), // BORROW: the cell owns its declared paths
        );
        cells.push(FreshCell {
            resolution,
            declared,
            comparable,
            idle_derived: derived_idle,
        });
    }
    if let Some(driver) = driver {
        for cell in &cells {
            let view = Cell::new(cell.comparable.values());
            let harness = driver.id().to_string(); // BORROW: .to_string() gives owned text
            agent_config::instructions(&view, harness.as_str())?; // BORROW: explicit .as_str()
            // The envelope is the driver's to read: here only the keys and the harness's entry.
            agent_config::hooks::<serde_json::Value>(&view, harness.as_str())?; // BORROW: explicit .as_str()
            refuse_unanswered(driver, &view)?;
            refuse_unlaid(
                driver,
                cell.comparable.values(),
                levels.references.map(|(_, store)| store),
            )?;
            driver.check_settings(&view)?;
        }
    }
    Ok(cells)
}

/// The form of a workspace path two files are compared in: without a leading `./`, in lower
/// case. The comparison folds case but does not normalise Unicode, as the workspace holds no
/// normalisation crate, so two spellings of one accented name stay distinct.
fn folded(path: &str) -> String {
    let mut rest = path;
    while let Some(stripped) = rest.strip_prefix("./") {
        rest = stripped;
    }
    rest.to_lowercase()
}

/// Refuses a cell whose workspace instruction text and a declared input mount a file at the
/// harness's workspace instruction file, which `targets` lists as the workspace path of each
/// input file with its input's name. Paths are compared as [`folded`] says, so `claude.md` and
/// `./CLAUDE.md` collide with `CLAUDE.md`, as they do on a file system that ignores case.
///
/// # Errors
/// [`DriverError::InstructionsCollide`] naming the input and the path when a cell sets
/// `instructions.workspace` and an input mounts the file or a path under it, and the driver's
/// [`DriverError`] for an instruction value it cannot read.
fn refuse_instruction_collision<'c>(
    driver: &dyn HarnessDriver, // TRAIT_OBJECT: the registry's driver, selected at run time
    cells: impl IntoIterator<Item = &'c Comparable>,
    targets: &[(String, String)],
) -> Result<(), DriverError> {
    let file = driver.workspace_instruction_file();
    let held = folded(file);
    let below = format!("{held}/");
    let harness = driver.id().to_string(); // BORROW: .to_string() gives owned text
    for comparable in cells {
        let view = Cell::new(comparable.values());
        let sets_text = agent_config::instructions(&view, harness.as_str())? // BORROW: explicit .as_str()
            .is_some_and(|found| found.workspace.is_some());
        if !sets_text {
            continue;
        }
        if let Some((_, kind)) = targets.iter().find(|(path, _)| {
            let path = folded(path);
            path == held || path.starts_with(&below)
        }) {
            return Err(DriverError::InstructionsCollide {
                path: pointer_of(["fixed", "instructions.workspace"]),
                input: kind.clone(),   // BORROW: the error owns the input's kind
                file: file.to_owned(), // BORROW: the error owns the path
            });
        }
    }
    Ok(())
}

/// What the store keeps of one stored cell: its record and the secrets any attempt saw.
struct Stored {
    comparable: Comparable,
    secrets: Vec<SecretPresence>,
    experiment: Digest,
}

/// What one replicate of a cell holds in the store.
#[derive(Default)]
struct Slot {
    /// The highest attempt present, sealed or not.
    highest: u32,
    /// The last sealed attempt, in key order, whose integrity is valid.
    valid: Option<RunKey>,
}

/// What a plan needs of the store, from one listing that reads each manifest once.
struct Ledger {
    /// The stored cells, grouped by the experiment that wrote them.
    groups: Vec<Vec<Stored>>,
    /// Every replicate of every stored cell, by cell and replicate.
    slots: BTreeMap<Digest, BTreeMap<u32, Slot>>,
    /// The unfinished attempts, each with the job its manifest names.
    open: Vec<(RunKey, Option<JobId>)>,
}

/// Reads the store once. Each stored cell's record is read from its last attempt, and its secrets
/// are the names marked present in any attempt.
fn read_ledger(store: &Store) -> Result<Ledger, PlanError> {
    let mut by_cell: BTreeMap<Digest, Vec<(RunKey, bool)>> = BTreeMap::new();
    for entry in store.runs().map_err(store_error)? {
        by_cell
            .entry(entry.key.cell().clone()) // BORROW: the map owns the cell digest
            .or_default()
            .push((entry.key, entry.done));
    }
    let mut groups: BTreeMap<Digest, Vec<Stored>> = BTreeMap::new();
    let mut slots: BTreeMap<Digest, BTreeMap<u32, Slot>> = BTreeMap::new();
    let mut open = Vec::new();
    for (cell, keys) in by_cell {
        let replicates = slots.entry(cell).or_default();
        let mut secrets: Vec<SecretPresence> = Vec::new();
        let mut last: Option<((u32, u32), RunManifest)> = None;
        for (key, done) in keys {
            let manifest = store.read_manifest(&key).map_err(store_error)?;
            for secret in manifest.secrets().iter().filter(|secret| secret.present) {
                if !secrets.iter().any(|seen| seen.name == secret.name) {
                    secrets.push(secret.clone()); // BORROW: the cell owns the names it saw
                }
            }
            let slot = replicates.entry(key.replicate()).or_default();
            slot.highest = slot.highest.max(key.attempt());
            if !done {
                open.push((key.clone(), manifest.job().cloned())); // BORROW: the ledger owns the key and the job
            } else if matches!(manifest.integrity(), Integrity::Valid) {
                slot.valid = Some(key.clone()); // BORROW: the slot owns the sealed key
            }
            let order = (key.replicate(), key.attempt());
            if last.as_ref().is_none_or(|(held, _)| order >= *held) {
                last = Some((order, manifest));
            }
        }
        if let Some((_, manifest)) = last {
            let experiment = manifest.experiment().clone(); // BORROW: the map and the cell both keep the digest
            groups.entry(experiment.clone()).or_default().push(Stored {
                // BORROW: .clone() gives the plan its own copy of the stored cell
                comparable: manifest.comparable().clone(),
                secrets,
                experiment,
            });
        }
    }
    Ok(Ledger {
        groups: groups.into_values().collect(),
        slots,
        open,
    })
}

/// The value with each reference pin it holds replaced by a placeholder, so two values that differ
/// only by a pin compare equal: a moved pin is a fact `check_facts` re-checks, and the cell stays
/// the cell.
fn masked(value: &ResolvedValue) -> Option<Value> {
    value.value().map(|json| {
        replace_in(value.path(), json.as_value(), &|_, held| {
            serde_json::from_value::<ReferencePin>(held.clone()) // BORROW: .clone() hands the JSON to the deserializer
                .ok()
                .map(|_| Value::String(String::from("pin")))
        })
    })
}

/// The pin each reference of `cell` holds, by the path it is at.
fn pins_of(cell: &Comparable) -> BTreeMap<FieldPath, Value> {
    cell.values()
        .iter()
        .filter_map(|value| value.value().map(|json| (value.path(), json.as_value())))
        .flat_map(|(path, json)| references_in(path, json))
        .filter(|(_, held)| serde_json::from_value::<ReferencePin>(held.clone()).is_ok()) // BORROW: .clone() hands the JSON to the deserializer
        .collect()
}

/// Reports whether a stored cell answers a fresh cell: they agree on every path but the facts.
///
/// A path the experiment file or an explicit argument sets must hold the same value in both. A
/// stored value the fresh cell has no counterpart for is a mismatch. Any other fresh value (from
/// a configuration file, a default or a derived step) may differ from the stored one, which is
/// then replayed.
fn answers(stored: &Comparable, cell: &FreshCell<'_>) -> bool {
    let fresh = cell.comparable.values();
    let counterpart = |path: &FieldPath| fresh.iter().find(|value| value.path() == path);
    let is_fact = |path: &FieldPath| path.as_str() == ISOLATION_IMAGE; // BORROW: explicit .as_str()
    // a moved pin is a re-checked fact (see `check_facts`), not another cell
    let same = |one: &ResolvedValue, other: &ResolvedValue| masked(one) == masked(other);
    if stored.harness().name != cell.comparable.harness().name {
        return false;
    }
    for value in stored
        .values()
        .iter()
        .filter(|value| !is_fact(value.path()))
    {
        match counterpart(value.path()) {
            None => return false,
            Some(own) if cell.declared.contains(value.path()) && !same(own, value) => return false,
            Some(_) => {}
        }
    }
    cell.declared
        .iter()
        .filter(|path| !is_fact(path))
        .all(|path| {
            stored.values().iter().any(|value| {
                value.path() == path && counterpart(path).is_some_and(|own| same(own, value))
            })
        })
}

/// The stored cell that answers each cell of the experiment, taken from the one past experiment
/// whose cells map one to one onto the cells of this one.
///
/// A past experiment none of whose cells answers is another experiment and is ignored.
fn match_stored<'a>(
    cells: &[FreshCell<'_>],
    groups: &'a [Vec<Stored>],
) -> Result<Vec<Option<&'a Stored>>, PlanError> {
    let mut chosen: Option<(&'a Stored, Vec<Option<&'a Stored>>)> = None;
    for group in groups {
        let hits: Vec<Vec<usize>> = group
            .iter()
            .map(|candidate| {
                (0..cells.len())
                    .filter(|index| {
                        cells
                            .get(*index)
                            .is_some_and(|cell| answers(&candidate.comparable, cell))
                    })
                    .collect()
            })
            .collect();
        if hits.iter().all(Vec::is_empty) {
            continue;
        }
        let unmatched: Vec<String> = group
            .iter()
            .zip(&hits)
            .filter(|(_, found)| found.is_empty())
            .map(|(candidate, _)| candidate.comparable.digest().to_string())
            .collect();
        if let Some(first) = group.first().filter(|_| !unmatched.is_empty()) {
            return Err(PlanError::StoredCellUnknown {
                experiment: first.experiment.to_string(),
                cells: unmatched,
            });
        }
        let mut slots: Vec<Option<&'a Stored>> = vec![None; cells.len()];
        for (candidate, found) in group.iter().zip(&hits) {
            let digest = candidate.comparable.digest().to_string();
            // BORROW: explicit .as_slice() instead of Deref coercion
            let [index] = found.as_slice() else {
                return Err(PlanError::StoredCellAmbiguous {
                    // BORROW: the error owns the digest text
                    first: digest.clone(),
                    second: digest,
                });
            };
            let Some(slot) = slots.get_mut(*index) else {
                continue;
            };
            if let Some(held) = slot {
                return Err(PlanError::StoredCellAmbiguous {
                    first: held.comparable.digest().to_string(),
                    second: digest,
                });
            }
            *slot = Some(candidate);
        }
        let first = group.first();
        match (chosen.take(), first) {
            (Some((held, _)), Some(next)) => {
                return Err(PlanError::StoredCellAmbiguous {
                    first: held.comparable.digest().to_string(),
                    second: next.comparable.digest().to_string(),
                });
            }
            (None, Some(next)) => chosen = Some((next, slots)),
            (held, None) => chosen = held,
        }
    }
    Ok(chosen.map_or_else(|| vec![None; cells.len()], |(_, slots)| slots))
}

/// The JSON a resolution holds at `path`.
fn resolved_json<'a>(resolution: &'a Resolution, path: &str) -> Option<&'a Value> {
    resolution
        .values
        .iter()
        // BORROW: explicit .as_str() instead of Deref coercion
        .find(|value| value.path().as_str() == path)
        .and_then(ResolvedValue::value)
        .map(JsonValue::as_value)
}

/// A deviation at `path` when the two facts differ.
pub(crate) fn differ(
    path: &str,
    stored: Option<Value>,
    observed: Option<Value>,
) -> Option<Deviation> {
    if stored == observed {
        return None;
    }
    let path: FieldPath = path.parse().ok()?;
    // EXPLICIT: a value that is not a JSON value the schema accepts is recorded as absent
    let wrap = |value: Option<Value>| value.and_then(|v| JsonValue::new(v).ok());
    Some(Deviation::new(path, wrap(stored), wrap(observed)))
}

/// Refuses two different names of one root, across `stored` and `fresh`, that map to one
/// deviation path.
fn check_names(stored: &Comparable, fresh: &Comparable) -> Result<(), PlanError> {
    // Each (path, name) once, in the order first met: the same name in both cells is no clash.
    let mut named: Vec<(String, &str)> = Vec::new();
    for cell in [stored, fresh] {
        let inputs = cell
            .inputs()
            .iter()
            // BORROW: explicit .as_str() instead of Deref coercion
            .map(|r| ("inputs", r.kind.as_str()));
        let environments = cell
            .environments()
            .iter()
            .map(|r| ("environments", r.plugin.name()));
        for (root, name) in inputs.chain(environments) {
            let entry = (format!("{root}.{}", FieldPath::segment_of(name)), name);
            if !named.contains(&entry) {
                named.push(entry);
            }
        }
    }
    match first_clash(named, |(path, _)| path.clone()) {
        Some(((_, first), (_, second))) => Err(PlanError::NameCollision {
            // BORROW: the error owns both names
            first: first.to_owned(),
            second: second.to_owned(),
        }),
        None => Ok(()),
    }
}

/// The digests of the typed roots that `stored` and `fresh` hold under one name each, as a
/// deviation per name whose digest differs: `inputs.<kind>` and `environments.<plugin>`.
fn check_roots(stored: &Comparable, fresh: &Comparable) -> Vec<Deviation> {
    let digests = |cell: &Comparable| -> BTreeMap<String, String> {
        let inputs = cell
            .inputs()
            .iter()
            // BORROW: explicit .as_str() instead of Deref coercion
            .map(|r| {
                (
                    format!("inputs.{}", FieldPath::segment_of(r.kind.as_str())),
                    r.digest.to_string(),
                )
            });
        let environments = cell.environments().iter().map(|r| {
            (
                format!("environments.{}", FieldPath::segment_of(r.plugin.name())),
                r.lock_digest.to_string(),
            )
        });
        inputs.chain(environments).collect()
    };
    let (was, now) = (digests(stored), digests(fresh));
    let paths: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    paths
        .into_iter()
        .filter_map(|path| {
            let text = |map: &BTreeMap<String, String>| map.get(path).cloned().map(Value::String);
            differ(path.as_str(), text(&was), text(&now)) // BORROW: explicit .as_str()
        })
        .collect()
}

/// The deviations of the references of a stored cell: each pin the fresh cell no longer holds,
/// by the path of the reference, so a moved tag shows the commit the run pinned and the one the
/// tag names now.
fn check_pins(stored: &Comparable, fresh: &Comparable) -> Vec<Deviation> {
    let (was, now) = (pins_of(stored), pins_of(fresh));
    let paths: BTreeSet<&FieldPath> = was.keys().chain(now.keys()).collect();
    paths
        .into_iter()
        // BORROW: .cloned() gives the deviation its own values
        .filter_map(|path| {
            differ(
                path.as_str(),
                was.get(path).cloned(),
                now.get(path).cloned(),
            )
        })
        .collect()
}

/// The facts of a stored cell that the fresh cell and resolution no longer hold: the image ID,
/// the harness version, the treatment's tag-to-commit pin and the digest of each input and
/// environment, in path order. A deviation holds names and digests, never a secret.
#[must_use]
pub fn check_facts(
    stored: &Comparable,
    fresh: &Comparable,
    resolution: &Resolution,
) -> Vec<Deviation> {
    let stored_image = stored
        .values()
        .iter()
        // BORROW: explicit .as_str() instead of Deref coercion
        .find(|value| value.path().as_str() == ISOLATION_IMAGE)
        .and_then(ResolvedValue::value)
        .map(|json| json.as_value().clone()); // BORROW: the deviation owns the stored value
    let observed_version = resolved_json(resolution, HARNESS)
        .and_then(|harness| harness.get("version"))
        .cloned(); // BORROW: the deviation owns the observed value
    let stored_treatment = serde_json::to_value(stored.treatment()).ok();
    let mut all: Vec<Deviation> = [
        differ(
            HARNESS_VERSION,
            Some(Value::String(stored.harness().version.to_string())),
            observed_version,
        ),
        differ(
            ISOLATION_IMAGE,
            stored_image,
            // BORROW: the deviation owns the observed value
            resolved_json(resolution, ISOLATION_IMAGE).cloned(),
        ),
        differ(
            TREATMENT,
            stored_treatment,
            // BORROW: the deviation owns the observed value
            resolved_json(resolution, TREATMENT).cloned(),
        ),
    ]
    .into_iter()
    .flatten()
    .chain(check_roots(stored, fresh))
    .chain(check_pins(stored, fresh))
    .collect();
    // BORROW: explicit .as_str() instead of Deref coercion
    all.sort_by(|a, b| a.path.as_str().cmp(b.path.as_str()));
    all
}

/// The deviation of the secrets: one entry at `secrets` that lists, by name, the secrets the
/// stored attempts saw present and the ones that are still present, when some are gone.
#[must_use]
pub fn check_secrets(
    stored: &[SecretPresence],
    present: &BTreeSet<SecretName>,
) -> Option<Deviation> {
    let was: BTreeSet<&SecretName> = stored
        .iter()
        .filter(|secret| secret.present)
        .map(|secret| &secret.name)
        .collect();
    let still: BTreeSet<&SecretName> = was
        .iter()
        .copied()
        .filter(|name| present.contains(*name))
        .collect();
    let names = |set: BTreeSet<&SecretName>| {
        Value::Array(
            set.into_iter()
                .map(|n| Value::String(n.to_string()))
                .collect(),
        )
    };
    differ(SECRETS, Some(names(was)), Some(names(still)))
}

/// Reports whether `job` still holds its lock.
fn job_is_live(store: &Store, job: &JobId) -> Result<bool, PlanError> {
    let path = store.layout().job_dir(job);
    match fs::metadata(&path) {
        Ok(_) => {}
        // EXPLICIT: a job whose directory is gone holds no lock
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(store_error(format!("{}: {error}", path.display()))),
    }
    let dir = JobDir::open(store.layout(), job).map_err(store_error)?;
    match JobLock::probe(&dir).map_err(store_error)? {
        LockState::Held => Ok(true),
        LockState::Free => Ok(false),
    }
}

/// Seals every unfinished attempt of `cells` as `invalid(interrupted)`; nothing is removed or
/// moved, and a job that still holds its lock refuses the plan before anything is sealed.
fn seal_open(
    store: &Store,
    open: &[(RunKey, Option<JobId>)],
    cells: &BTreeSet<Digest>,
) -> Result<(), PlanError> {
    let open: Vec<&(RunKey, Option<JobId>)> = open
        .iter()
        .filter(|(key, _)| cells.contains(key.cell()))
        .collect();
    for (_, job) in &open {
        if let Some(job) = job
            && job_is_live(store, job)?
        {
            return Err(PlanError::ExperimentLocked);
        }
    }
    for (key, _) in open {
        store.seal_interrupted(key).map_err(store_error)?;
    }
    Ok(())
}

/// Decides the runs of `file`, each cell under the resolution of its treatment level, taking the
/// experiment lock when `mode` is [`PlanMode::Hold`]. One resolution is the single level of a file
/// with at most one treatment level.
///
/// A cell with a stored run is replayed from the stored `Comparable`, and its four re-checked
/// facts (image ID, harness version, secrets present, tag-to-commit) must still hold. Under
/// [`PlanMode::Hold`] every unfinished attempt of the experiment is sealed first; a replicate
/// with a valid sealed attempt is skipped and any other gets the next attempt number. The runs
/// are in the order [`run_order`] gives, seeded from the experiment digest.
///
/// # Errors
/// [`PlanError::ExperimentLocked`] when another supervisor holds the experiment,
/// [`PlanError::Changed`] when a re-checked fact differs and `force` is [`Force::No`],
/// [`PlanError::Cell`] when a treatment level has no resolution, [`PlanError::Driver`] when a
/// cell sets the workspace instruction text and an input of `ctx` mounts the instruction file,
/// and the other [`PlanError`] variants when the cells or the store cannot be read.
pub fn plan_runs<'a>(
    ctx: &PlanCtx,
    file: &ExperimentFile,
    levels: impl Into<Levels<'a>>,
    force: Force,
    mode: PlanMode,
) -> Result<PlanOutcome, PlanError> {
    let levels = levels.into();
    let lock = match mode {
        PlanMode::Hold => Some(take_lock(ctx.experiment_lock.as_path())?),
        PlanMode::Check => {
            probe_lock(ctx.experiment_lock.as_path())?;
            None
        }
    };
    let cells = fresh_cells(file, &levels, ctx.driver.as_deref())?;
    if let Some(driver) = ctx.driver.as_deref() {
        refuse_instruction_collision(
            driver,
            cells.iter().map(|cell| &cell.comparable),
            ctx.input_targets.as_slice(), // BORROW: explicit .as_slice()
        )?;
    }
    let ledger = read_ledger(&ctx.store)?;
    // BORROW: explicit .as_slice() instead of Deref coercion
    let matched = match_stored(cells.as_slice(), ledger.groups.as_slice())?;

    let experiment = matched.iter().flatten().next().map_or_else(
        || {
            let all: Vec<Digest> = cells.iter().map(|cell| cell.comparable.digest()).collect();
            // BORROW: explicit .as_slice() instead of Deref coercion
            experiment_digest(all.as_slice())
        },
        // BORROW: the outcome owns the stored group's digest
        |held| held.experiment.clone(),
    );
    // a stored group under another digest than the fresh one has its own lock file
    let fresh_experiment = {
        let all: Vec<Digest> = cells.iter().map(|cell| cell.comparable.digest()).collect();
        // BORROW: explicit .as_slice() instead of Deref coercion
        experiment_digest(all.as_slice())
    };
    let mut lock = lock;
    let mut relisted = None;
    if experiment != fresh_experiment {
        let path = ctx.store.layout().experiment_lock(&experiment);
        match mode {
            PlanMode::Hold => {
                let group = lock_file(path.as_path())?;
                lock = lock.map(|held| held.with_group(group));
                // A job of the group may have sealed runs before its lock was taken here, so the
                // runs are read again under it.
                relisted = Some(read_ledger(&ctx.store)?);
            }
            PlanMode::Check => probe_lock(path.as_path())?,
        }
    }
    let mut fresh: BTreeMap<CellId, Comparable> = BTreeMap::new();
    let mut idle_derived: BTreeSet<CellId> = BTreeSet::new();
    let mut digests: BTreeSet<Digest> = BTreeSet::new();
    let mut per_cell: Vec<(Digest, Option<Comparable>, Vec<Deviation>)> = Vec::new();
    let mut changed: Vec<Deviation> = Vec::new();
    for (cell, found) in cells.iter().zip(matched) {
        let (digest, pinned, deviations) = match found {
            Some(held) => {
                check_names(&held.comparable, &cell.comparable)?;
                let mut deviations =
                    check_facts(&held.comparable, &cell.comparable, cell.resolution);
                // BORROW: explicit .as_slice() instead of Deref coercion
                deviations.extend(check_secrets(held.secrets.as_slice(), &ctx.secrets_present));
                (
                    held.comparable.digest(),
                    // BORROW: the plan carries the stored cell as written
                    Some(held.comparable.clone()),
                    deviations,
                )
            }
            None => (cell.comparable.digest(), None, Vec::new()),
        };
        for deviation in &deviations {
            if !changed.contains(deviation) {
                // BORROW: the refusal lists each changed fact once
                changed.push(deviation.clone());
            }
        }
        digests.insert(digest.clone()); // BORROW: the set keeps the digest beside the plan
        // BORROW: the map keeps the digest and the fresh cell beside the plan
        fresh.insert(digest.clone(), cell.comparable.clone());
        if cell.idle_derived {
            idle_derived.insert(digest.clone());
        }
        per_cell.push((digest, pinned, deviations));
    }
    if force == Force::No && !changed.is_empty() {
        return Err(PlanError::Changed(changed));
    }

    let runs = relisted.as_ref().unwrap_or(&ledger);
    if mode == PlanMode::Hold {
        // BORROW: explicit .as_slice() instead of Deref coercion
        seal_open(&ctx.store, runs.open.as_slice(), &digests)?;
    }

    // Sealing an unfinished attempt makes it neither valid nor absent, so the ledger read before
    // sealing still decides every replicate.
    let mut plans = Vec::new();
    let mut sealed = Vec::new();
    for (cell, replicate) in run_order(
        per_cell.len(),
        levels.replicates(file)?,
        seed_of(&experiment),
    ) {
        let Some((digest, pinned, deviations)) = per_cell.get(cell) else {
            continue;
        };
        let slot = runs
            .slots
            .get(digest)
            .and_then(|replicates| replicates.get(&replicate));
        if let Some(key) = slot.and_then(|slot| slot.valid.as_ref()) {
            sealed.push(key.clone()); // BORROW: the outcome owns the sealed key
            continue;
        }
        let Some(attempt) = slot.map_or(0, |slot| slot.highest).checked_add(1) else {
            return Err(PlanError::AttemptOverflow {
                cell: digest.to_string(),
                replicate,
            });
        };
        let key = RunKey::new(digest.clone(), replicate, attempt) // BORROW: the key owns its cell
            .map_err(store_error)?;
        plans.push(RunPlan {
            key,
            cell: digest.clone(),   // BORROW: the plan owns its cell digest
            stored: pinned.clone(), // BORROW: the plan owns the stored cell
            attempt,
            deviations: deviations.clone(), // BORROW: every new attempt owns the deviations
        });
    }
    Ok(PlanOutcome {
        plans,
        sealed,
        lock,
        experiment,
        fresh,
        idle_derived,
    })
}
