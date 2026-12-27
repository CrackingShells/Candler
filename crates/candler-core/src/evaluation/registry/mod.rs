//! Plug-in manifests and suites, checked without spawning anything, and the environment preflight.
//!
//! `Registry::load` reads plug-in manifests and keeps each with its directory.
//! `Registry::check_suite` checks a suite against what the evaluators described: it is pure, and
//! the engine obtains the descriptions from the protocol client first. A `snapshots` need is
//! refused as unsupported in this version, and an `inputs` need may not name `build_inputs`.

use std::io;
use std::path::PathBuf;

use candler_schemas::evaluation::EvaluationError;
use candler_schemas::primitives::{ExpectationId, Name};

mod environment;
mod manifest;
mod needs;
mod suite;

#[cfg(test)]
pub(crate) use environment::EnvironmentStep;
pub(crate) use environment::{EnvironmentKey, default_env_root, register_evaluation_steps};
#[cfg(test)]
pub(crate) use manifest::MANIFEST_NAMES;
pub(crate) use manifest::{Plugin, Registry, discover_manifests};
pub use needs::NeedError;
pub(crate) use suite::{CheckedEntry, CheckedSuite};

/// Why a manifest could not be loaded or a suite could not be accepted.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RegistryError {
    /// A manifest file that cannot be read.
    #[error("cannot read the plug-in manifest {}: {source}", path.display())]
    Read {
        /// The manifest path.
        path: PathBuf,
        /// The operating-system error.
        #[source]
        source: io::Error,
    },
    /// A manifest that is not a valid plug-in manifest.
    #[error("the plug-in manifest {} is not valid: {source}", path.display())]
    Manifest {
        /// The manifest path.
        path: PathBuf,
        /// What the schema reader reported.
        #[source]
        source: EvaluationError,
    },
    /// A plug-in directory that holds no manifest.
    #[error("the plug-in directory {} holds no `plugin.toml` or `candler-plugin.toml`", dir.display())]
    NoManifest {
        /// The directory.
        dir: PathBuf,
    },
    /// A plug-in directory that holds more than one manifest.
    #[error("the plug-in directory {} holds both `plugin.toml` and `candler-plugin.toml`", dir.display())]
    ManyManifests {
        /// The directory.
        dir: PathBuf,
    },
    /// Two manifests that carry the same plug-in name.
    #[error("plug-in manifest name `{name}` is declared twice")]
    DuplicatePlugin {
        /// The repeated name.
        name: Name,
    },
    /// A `describe` answer that disagrees with its manifest.
    #[error(
        "plug-in `{plugin}` described itself with {field} `{described}`, its manifest says `{manifest}`"
    )]
    DescribeMismatch {
        /// The plug-in, by its manifest name.
        plugin: Name,
        /// The field that differs: `name` or `version`.
        field: &'static str,
        /// The manifest's value.
        manifest: String,
        /// The described value.
        described: String,
    },
    /// An entry whose evaluator has no loaded manifest.
    #[error("entry {entry}: evaluator `{evaluator}` has no loaded plug-in manifest")]
    UnknownEvaluator {
        /// The entry.
        entry: ExpectationId,
        /// The evaluator it names.
        evaluator: Name,
    },
    /// An entry whose evaluator has a manifest but no `describe` answer.
    #[error("entry {entry}: evaluator `{evaluator}` has no `describe` answer")]
    NotDescribed {
        /// The entry.
        entry: ExpectationId,
        /// The evaluator it names.
        evaluator: Name,
    },
    /// An entry whose evaluator described a version outside the range the entry names.
    #[error(
        "entry {entry}: plug-in `{plugin}` described version {described}, outside the range `{range}`"
    )]
    VersionOutsideRange {
        /// The entry.
        entry: ExpectationId,
        /// The plug-in, by evaluator name.
        plugin: Name,
        /// The described version.
        described: String,
        /// The entry's version range.
        range: String,
    },
    /// An entry whose kind its evaluator does not describe.
    #[error("entry {entry}: evaluator `{evaluator}` declares no kind `{kind}`")]
    UnknownKind {
        /// The entry.
        entry: ExpectationId,
        /// The evaluator it names.
        evaluator: Name,
        /// The kind it names.
        kind: Name,
    },
    /// A kind whose params schema does not compile.
    #[error("entry {entry}: the params schema of kind `{kind}` does not compile: {detail}")]
    BadParamsSchema {
        /// The entry.
        entry: ExpectationId,
        /// The kind.
        kind: Name,
        /// What the validator reported.
        detail: String,
    },
    /// Params that fail the kind's params schema.
    #[error("entry {entry}: params of kind `{kind}` fail the schema at \"{pointer}\": {detail}")]
    Params {
        /// The entry.
        entry: ExpectationId,
        /// The kind.
        kind: Name,
        /// The JSON pointer of the first fault; empty for the params object itself.
        pointer: String,
        /// What the validator reported.
        detail: String,
    },
    /// No directory holds the user state, so there is no environment root.
    #[error("no state home for the environments: neither XDG_STATE_HOME nor HOME is set")]
    NoStateHome,
    /// A file of a plug-in environment that cannot be read.
    #[error("cannot read {} for the environment digest: {source}", path.display())]
    EnvironmentFile {
        /// The file.
        path: PathBuf,
        /// The operating-system error.
        #[source]
        source: io::Error,
    },
    /// A need the core cannot meet.
    #[error("entry {entry}: kind `{kind}`: {source}")]
    Need {
        /// The entry.
        entry: ExpectationId,
        /// The kind.
        kind: Name,
        /// Which need, and why.
        #[source]
        source: NeedError,
    },
}

#[cfg(test)]
mod tests;
