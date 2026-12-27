//! The refusal codes of the errors of the operations.
//!
//! One `refusal_table!` call per error type: a variant without a row does not compile. The `when`
//! and `at` sentences are written for a coding agent, because the contract pages' tables of
//! refusals are generated from them. `docs/contract/codes.toml` registers the codes, and a test
//! checks the two against each other.

use std::error::Error;

use candler_schemas::refusal::{CatalogRow, Catalogued, Refusal, RefusalCode, Side, pointer_of};
use candler_schemas::refusal_table;

use crate::ops::error::{Carried, OpError};

/// A refusal of an operation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OpRefusal {
    /// No store root is named by the command line, the environment or the configuration.
    #[error("no store: pass --store, set CANDLER_STORE or configure store.root")]
    NoStore,
    /// `--set` names a setting that an experiment file's field replaced.
    #[error(
        "`{path}` is no longer a setting: set the `source` of the skill's reference at `skills.<name>` in the experiment file"
    )]
    RetiredSetting {
        /// The path of the retired setting.
        path: String,
    },
    /// `--set` names a key under `request` that no request setting has.
    #[error(
        "`{path}` is not a request setting: the known ones are {}",
        known_request_keys()
    )]
    UnknownRequestKey {
        /// The path `--set` named.
        path: String,
    },
    /// `request.harness` names a harness that this binary does not ship.
    #[error("`{name}` is not a harness this binary ships: the registered ones are {registered}")]
    UnknownHarness {
        /// The name the request gave.
        name: String,
        /// The registered names, joined.
        registered: String,
    },
    /// A dotted path that no path class of the surface knows, written under `[fixed]`, in a
    /// factor or in `--set`.
    #[error("`{path}` is not a path of the experiment surface; it is written in {location}")]
    UnknownFieldPath {
        /// The dotted path.
        path: String,
        /// Where it was written.
        location: FieldLocation,
    },
    /// An import rules file that is not the rules format: not TOML, a field missing, or a field
    /// the format does not have.
    #[error("{detail}")]
    RulesInvalid {
        /// What the TOML parser reported.
        detail: String,
    },
    /// `evaluate` finds no plug-in directory under `plugins.dirs`: there is no `candler.toml`, or
    /// its list is empty.
    #[error(
        "no plug-in directory: list one under `plugins.dirs` in a `candler.toml` at or above the working directory"
    )]
    NoPluginDirs,
    /// `slots.evaluators` is 0, so no evaluator could ever run.
    #[error("no evaluator slot to run in: slots.evaluators is 0")]
    NoEvaluatorSlots,
    /// The experiment file `run` or `resolve` was given cannot be read.
    #[error("cannot read {path}: {detail}")]
    ExperimentUnreadable {
        /// The path as the caller gave it.
        path: String,
        /// What the operating system reported.
        detail: String,
    },
    /// `inspect` was given a target that is none of its three forms.
    #[error("`{target}` is none of: {}", FORMS)]
    InspectTargetInvalid {
        /// The target as the caller gave it.
        target: String,
    },
    /// No run of the store starts with the prefix `inspect` was given.
    #[error("no run of the store starts with `{target}`")]
    NoSuchRun {
        /// The prefix as the caller gave it.
        target: String,
    },
    /// Several runs of the store start with the prefix `inspect` was given.
    #[error("`{target}` starts {count} runs: {listed}{tail}; give more of the key")]
    AmbiguousRun {
        /// The prefix as the caller gave it.
        target: String,
        /// How many runs start with it.
        count: usize,
        /// The first of their keys, joined.
        listed: String,
        /// How many more there are, as words, or nothing.
        tail: String,
    },
    /// The directory `inspect` was given is not a run directory of a store.
    #[error("`{path}`: {detail}")]
    RunDirectoryInvalid {
        /// The path as the caller gave it.
        path: String,
        /// What is wrong with it.
        detail: String,
    },
    /// An evaluator option holds text that is not `name@version`.
    #[error("{flag} `{text}`: {detail}")]
    EvaluatorInvalid {
        /// The option.
        flag: String,
        /// The text as the caller gave it.
        text: String,
        /// Why it does not parse.
        detail: String,
    },
    /// `diff` found no expectation graded by both evaluators.
    #[error("nothing compared between {from} and {to}")]
    NothingCompared {
        /// The base evaluator.
        from: String,
        /// The compared evaluator.
        to: String,
    },
}

/// The three forms a target of `inspect` takes, as the refusals list them.
pub const FORMS: &str = "a run directory (`<store>/runs/<key>`), a prefix of a run key (at least 6 characters), or a job id";

/// Where an experiment's dotted path was written.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldLocation {
    /// A key of `[fixed]`.
    Fixed,
    /// A factor of the experiment file: its own `path`, or a leaf of one of its levels, given as
    /// the index of the level and the keys down to the leaf.
    Factor {
        /// The index of the factor in `factors`.
        index: usize,
        /// The level and the keys of the leaf, when the path comes from a table level.
        leaf: Option<(usize, Vec<String>)>,
    },
    /// A `--set` argument.
    Set,
}

impl std::fmt::Display for FieldLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fixed => f.write_str("`[fixed]`"),
            Self::Factor { index, .. } => write!(f, "the factor at `/factors/{index}`"),
            Self::Set => f.write_str("`--set`"),
        }
    }
}

/// The pointer into the experiment file of the place an unknown path was written, or `None` for
/// `--set`, which is no document.
fn unknown_path_pointer(path: &str, location: &FieldLocation) -> Option<String> {
    match location {
        FieldLocation::Fixed => Some(pointer_of(["fixed", path])),
        FieldLocation::Factor { index, leaf: None } => {
            Some(pointer_of(["factors", index.to_string().as_str(), "path"]))
        }
        FieldLocation::Factor {
            index,
            leaf: Some((level, keys)),
        } => {
            let (index, level) = (index.to_string(), level.to_string());
            let head = ["factors", index.as_str(), "levels", level.as_str()];
            Some(pointer_of(
                head.into_iter().chain(keys.iter().map(String::as_str)),
            ))
        }
        FieldLocation::Set => None,
    }
}

/// The request settings, each in backticks, as the refusal of an unknown one lists them.
fn known_request_keys() -> String {
    crate::resolve::paths::request_keys::<2>()
        .iter()
        .map(|key| format!("`{key}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The pointer of the place in the experiment file where an [`OpRefusal`] sits, if it names one.
fn op_refusal_path(error: &OpRefusal) -> Option<String> {
    match error {
        OpRefusal::UnknownFieldPath { path, location } => {
            unknown_path_pointer(path.as_str(), location)
        }
        OpRefusal::NoStore
        | OpRefusal::RetiredSetting { .. }
        | OpRefusal::UnknownRequestKey { .. }
        | OpRefusal::UnknownHarness { .. }
        | OpRefusal::RulesInvalid { .. }
        | OpRefusal::NoPluginDirs
        | OpRefusal::NoEvaluatorSlots
        | OpRefusal::ExperimentUnreadable { .. }
        | OpRefusal::InspectTargetInvalid { .. }
        | OpRefusal::NoSuchRun { .. }
        | OpRefusal::AmbiguousRun { .. }
        | OpRefusal::RunDirectoryInvalid { .. }
        | OpRefusal::EvaluatorInvalid { .. }
        | OpRefusal::NothingCompared { .. } => None,
    }
}

refusal_table! {
    OpRefusal, path = op_refusal_path;
    NoStore { .. } => row(
        "config.no_store",
        Side::Config,
        "No store root resolves at all: neither `--store` nor `CANDLER_STORE` is given, no `candler.toml` is found at or above the working directory, and the user has no state home (`$XDG_STATE_HOME`, else `~/.local/state`), so there is no default store either.",
        "-",
    ),
    RetiredSetting { .. } => row(
        "config.retired_setting",
        Side::Config,
        "`--set` names `request.treatment_source`, which the `source` of the skill's reference at `skills.<name>` replaced.",
        "-",
    ),
    UnknownRequestKey { .. } => row(
        "experiment.unknown_request_key",
        Side::Experiment,
        "`--set` names a key under `request` that is none of the request settings, such as a misspelt `request.harnes`.",
        "-",
    ),
    UnknownHarness { .. } => row(
        "experiment.unknown_harness",
        Side::Experiment,
        "`request.harness`, written as `name` under `[harness]` or given to `--set`, names a harness that is not registered in this binary; the refusal lists the registered names.",
        "-",
    ),
    UnknownFieldPath { .. } => row(
        "experiment.unknown_path",
        Side::Experiment,
        "A dotted path under `[fixed]`, in a factor or in `--set` is none that the experiment surface has, such as a misspelt `model.idd`.",
        "The key under `/fixed`, the `path` of the factor, or the key of the level's table that holds the path; none for `--set`.",
    ),
    RulesInvalid { .. } => row(
        "config.import_rules_invalid",
        Side::Config,
        "The import rules file given to `ingest --rules` is not the rules format: it is not TOML, a field is missing, or a field is not one the format has.",
        "-",
    ),
    NoPluginDirs { .. } => row(
        "config.no_plugin_dirs",
        Side::Config,
        "`evaluate` is run where no `candler.toml` at or above the working directory lists a plug-in directory under `plugins.dirs`.",
        "-",
    ),
    NoEvaluatorSlots { .. } => row(
        "config.no_evaluator_slots",
        Side::Config,
        "`slots.evaluators` is 0 in the user configuration, so the pool that evaluators draw from has no slot.",
        "-",
    ),
    ExperimentUnreadable { .. } => row(
        "config.experiment_unreadable",
        Side::Config,
        "The experiment file given to `run` or `resolve` does not exist or cannot be read.",
        "-",
    ),
    InspectTargetInvalid { .. } => row(
        "config.inspect_target_invalid",
        Side::Config,
        "The target given to `inspect` is none of a run directory, a prefix of a run key of at least 6 characters, or a job id.",
        "-",
    ),
    NoSuchRun { .. } => row(
        "config.no_such_run",
        Side::Config,
        "No run of the store has a key that starts with the prefix given to `inspect`.",
        "-",
    ),
    AmbiguousRun { .. } => row(
        "config.ambiguous_run",
        Side::Config,
        "More than one run of the store has a key that starts with the prefix given to `inspect`.",
        "-",
    ),
    RunDirectoryInvalid { .. } => row(
        "config.run_directory_invalid",
        Side::Config,
        "The directory given to `inspect` holds a `manifest.json` but is not named by a run key, or is not below the `runs` directory of a store.",
        "-",
    ),
    EvaluatorInvalid { .. } => row(
        "config.evaluator_invalid",
        Side::Config,
        "`--evaluator`, `--from` or `--to` holds text that is not `name@version` with a SemVer 2.0 version.",
        "-",
    ),
    NothingCompared { .. } => row(
        "config.nothing_compared",
        Side::Config,
        "`diff` found no expectation that both evaluators graded in the same run, such as an evaluator version the store lacks.",
        "-",
    ),
}

/// The pointer of the place where an [`OpError`] sits, if it names one.
fn op_error_path(error: &OpError) -> Option<String> {
    match error {
        OpError::Coded {
            refusal, pointer, ..
        } => pointer.clone().or_else(|| Refusal::path(refusal)), // BORROW: the path is owned text
        OpError::JobFailed(job) => Refusal::path(job),
        OpError::Refused { .. } | OpError::Failed { .. } | OpError::Runtime { .. } => None,
    }
}

refusal_table! {
    OpError, path = op_error_path;
    Refused { .. } => row(
        "candler.internal",
        Side::Candler,
        "A refusal that the verb that raises it has not given a code yet.",
        "-",
    ),
    Failed { .. } => row(
        "candler.internal",
        Side::Candler,
        "A verb failed; the record carries the code of the refusal found in the chain of causes, and this one when the chain holds none.",
        "-",
    ),
    Runtime { .. } => row(
        "candler.internal",
        Side::Candler,
        "The process could not run the verb at all.",
        "-",
    ),
    Coded { refusal, .. } => delegate(refusal, Side::Config),
    JobFailed(job) => delegate(job, Side::Candler),
}

impl Refusal for Box<dyn Carried> {
    fn code(&self) -> RefusalCode {
        (**self).code()
    }

    fn side(&self) -> Side {
        (**self).side()
    }

    fn path(&self) -> Option<String> {
        (**self).path()
    }
}

/// The rows of the errors of the operations.
pub(crate) fn catalog() -> Vec<CatalogRow> {
    let tables: [&'static [CatalogRow]; 2] = [
        <OpRefusal as Catalogued>::rows(),
        <OpError as Catalogued>::rows(),
    ];
    tables
        .iter()
        .flat_map(|rows| rows.iter().copied())
        .collect()
}

/// `error` as the refusal it answers with, when it is an [`OpRefusal`], or an [`OpError`] that
/// holds one or is Candler's own.
pub(crate) fn coded<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    if let Some(found) = error.downcast_ref::<OpRefusal>() {
        return Some(found);
    }
    let error = error.downcast_ref::<OpError>()?;
    match error {
        OpError::Coded { .. } | OpError::JobFailed(_) => error.carried_refusal(),
        // the walk goes on to the cause, which names the refusal
        OpError::Failed { .. } => None,
        OpError::Refused { .. } | OpError::Runtime { .. } => Some(error),
    }
}
