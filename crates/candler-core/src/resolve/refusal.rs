//! The refusal codes of the errors of resolution: the configuration files, the preflight and the resolver.
//!
//! One `refusal_table!` call per error type: a variant without a row does not compile. The `when`
//! and `at` sentences are written for a coding agent, because the contract pages' tables of
//! refusals are generated from them. `docs/contract/codes.toml` registers the codes, and a test
//! checks the two against each other.

use std::error::Error;

use crate::refusal::wrapper_table;
use crate::resolve::config::ConfigError;
use crate::resolve::preflight::{PreflightError, ResolveError};
use crate::resolve::steps::egress::EgressRefusal;
use crate::resolve::steps::env::EnvRefusal;
use crate::resolve::steps::ground_truth::GroundTruthRefusal;
use crate::resolve::steps::plugin_environment::PluginEnvironmentRefusal;
use crate::resolve::steps::reference_pin::ReferenceRefusal;
use crate::resolve::steps::session::SessionRefusal;
use candler_schemas::refusal::{CatalogRow, Catalogued, Refusal, Side, pointer_of};
use candler_schemas::refusal_table;

/// The path of an error that names no place in a document.
fn no_path<E>(_error: &E) -> Option<String> {
    None
}

/// The pointer of the place in a document where a [`ConfigError`] sits, if it names one.
fn config_error_path(error: &ConfigError) -> Option<String> {
    match error {
        ConfigError::UnknownKey { key, .. }
        | ConfigError::MachineWideKey { key, .. }
        | ConfigError::WrongType { key, .. }
        | ConfigError::UpstreamCa { key, .. } => Some(pointer_of(key.split('.'))),
        ConfigError::Read { .. } | ConfigError::Parse { .. } | ConfigError::RelativeCwd { .. } => {
            None
        }
    }
}

/// The pointer of the place in a document where a [`ResolveError`] sits, if it names one.
fn resolve_error_path(error: &ResolveError) -> Option<String> {
    match error {
        ResolveError::Value(inner) => Refusal::path(inner),
        ResolveError::Session(inner) => Refusal::path(inner),
        ResolveError::Egress(inner) => Refusal::path(inner),
        ResolveError::PluginEnvironment(inner) => Refusal::path(inner),
        ResolveError::GroundTruth(inner) => Refusal::path(inner),
        ResolveError::Reference(inner) => Refusal::path(inner),
        ResolveError::Env(inner) => Refusal::path(inner),
        ResolveError::RetiredForm(inner) => Refusal::path(inner),
        ResolveError::ReplicatesPath { path } => Some(pointer_of(path.split('.'))),
        ResolveError::NonUtf8Path { .. }
        | ResolveError::DuplicateStep { .. }
        | ResolveError::DerivedTwice { .. }
        | ResolveError::Preflight { .. }
        | ResolveError::Format(..) => None,
    }
}

refusal_table! {
    ConfigError, path = config_error_path;
    Read { .. } => row(
        "config.file_unreadable",
        Side::Config,
        "A configuration file exists and cannot be read.",
        "-",
    ),
    Parse { .. } => row(
        "config.toml_invalid",
        Side::Config,
        "A configuration file is not valid TOML.",
        "-",
    ),
    UnknownKey { .. } => row(
        "config.unknown_key",
        Side::Config,
        "A configuration file holds a key that no table defines, such as a misspelt setting.",
        "The unknown key in the configuration file named in the message.",
    ),
    MachineWideKey { .. } => row(
        "config.machine_wide_key",
        Side::Config,
        "A project configuration sets a machine-wide key, which only the user configuration may set.",
        "The key in the project configuration file named in the message.",
    ),
    WrongType { .. } => row(
        "config.wrong_type",
        Side::Config,
        "A configuration key holds a value of the wrong type.",
        "The key in the configuration file named in the message.",
    ),
    RelativeCwd { .. } => row(
        "config.cwd_not_absolute",
        Side::Config,
        "The working directory is not an absolute path, so no ancestor can be searched for a configuration.",
        "-",
    ),
    UpstreamCa { .. } => row(
        "config.upstream_ca_invalid",
        Side::Config,
        "`gateway.upstream_ca` names a file that cannot be read or holds no PEM certificate.",
        "The `gateway.upstream_ca` key in the user configuration file named in the message.",
    ),
}

refusal_table! {
    PreflightError, path = no_path;
    Failed { .. } => row(
        "resolve.preflight_step_failed",
        Side::Environment,
        "A preflight step failed before it could report, for example a missing directory or program.",
        "-",
    ),
}

refusal_table! {
    SessionRefusal, path = no_path;
    Refused { .. } => row(
        "experiment.session_refused",
        Side::Experiment,
        "A cell's session settings are refused: `runner.mode` is not `headless` or `session`, `runner.idle_s` is not whole seconds or `none`, `runner.idle_s` is set on a cell that is not a session, or the harness's driver cannot run a session.",
        "-",
    ),
}

refusal_table! {
    EgressRefusal, path = no_path;
    Invalid { .. } => row(
        "isolation.egress_invalid",
        Side::Experiment,
        "`isolation.egress` is not a list of `host:port` strings, or an entry is an IP literal, holds a wildcard, a scheme or a path, has no port or a port outside 1 to 65535, or is not an RFC 1123 hostname with at least one dot.",
        "-",
    ),
    WithBridge { .. } => row(
        "isolation.egress_with_bridge",
        Side::Experiment,
        "A cell sets `isolation.egress` and `isolation.network = bridge`, which reaches the whole internet.",
        "-",
    ),
}

/// The pointer of the `env` entry an [`EnvRefusal`] names.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a refusal table takes a function that returns an optional pointer"
)]
fn env_refusal_path(error: &EnvRefusal) -> Option<String> {
    match error {
        EnvRefusal::Source { path } => Some(pointer_of(path.split('.'))),
        EnvRefusal::Reserved { .. }
        | EnvRefusal::Invalid { .. }
        | EnvRefusal::Secret { .. }
        | EnvRefusal::TokenSecret { .. } => Some(pointer_of(["env", error.name()])),
    }
}

refusal_table! {
    EnvRefusal, path = env_refusal_path;
    Reserved { .. } => row(
        "experiment.env_reserved",
        Side::Experiment,
        "An entry of the `env` table names a variable Candler sets for the harness process itself.",
        "The key of the entry in the `env` table.",
    ),
    Invalid { .. } => row(
        "experiment.env_name_invalid",
        Side::Experiment,
        "An entry of the `env` table has a name that is not a variable name: it must match `[A-Za-z_][A-Za-z0-9_]*`.",
        "The key of the entry in the `env` table.",
    ),
    Source { .. } => row(
        "experiment.env_source",
        Side::Experiment,
        "A `[fixed]` key, a factor or a `--set` names the path `env`; the `[env]` table is its only source.",
        "The path that was written.",
    ),
    Secret { .. } => row(
        "experiment.env_secret",
        Side::Experiment,
        "An entry of the `env` table names a secret the experiment declares; a secret's value reaches the gateway only.",
        "The key of the entry in the `env` table.",
    ),
    TokenSecret { .. } => row(
        "experiment.env_token_secret",
        Side::Experiment,
        "An entry of the `env` table is named like `model.token_secret`, the secret that holds the gateway token, whose value reaches the gateway only.",
        "The key of the entry in the `env` table.",
    ),
}

refusal_table! {
    PluginEnvironmentRefusal, path = no_path;
    Missing { .. } => row(
        "isolation.plugin_environment_missing",
        Side::Experiment,
        "`isolation.build.plugin` selects an agent environment that the plug-in does not offer.",
        "-",
    ),
}

refusal_table! {
    GroundTruthRefusal, path = no_path;
    Exposed { .. } => row(
        "isolation.ground_truth_exposed",
        Side::Experiment,
        "The bytes of an evaluator-only input are also in what the agent receives: the Dockerfile or the build context of the experiment or of a plug-in environment, an agent input of the experiment or of a plug-in environment, or the treatment's skill tree. A renamed copy is found; an empty file, and a compressed or transformed copy, are not.",
        "-",
    ),
}

refusal_table! {
    ReferenceRefusal, path = no_path;
    Absent { .. } => row(
        "config.reference_absent",
        Side::Experiment,
        "A `ref:<config path>/<subpath>` entry of `isolation.build.context` or `isolation.build.requirements` names a configuration path at which the cell holds no reference.",
        "-",
    ),
    NotLocal { .. } => row(
        "config.reference_source_not_local",
        Side::Experiment,
        "A reference names a `source` with a URL scheme. A source is a local directory: Candler fetches nothing from a remote.",
        "-",
    ),
}

wrapper_table! {
    ResolveError, path = resolve_error_path;
    NonUtf8Path { .. } => row(
        "resolve.path_not_unicode",
        Side::Config,
        "A path that has to be written as a JSON string is not valid UTF-8.",
        "-",
    ),
    Value (inner) => delegate(inner, Side::Config),
    Format (inner) => value(inner, "resolve.value_invalid", Side::Config, "A value of the resolution has the wrong form for what it names, such as a name with a space."),
    DuplicateStep { .. } => row(
        "candler.internal",
        Side::Candler,
        "Two preflight steps were registered under one name.",
        "-",
    ),
    DerivedTwice { .. } => row(
        "candler.internal",
        Side::Candler,
        "Two preflight steps derive the same path.",
        "-",
    ),
    Session (inner) => delegate(inner, Side::Experiment),
    Egress (inner) => delegate(inner, Side::Experiment),
    PluginEnvironment (inner) => delegate(inner, Side::Experiment),
    GroundTruth (inner) => delegate(inner, Side::Experiment),
    Reference (inner) => delegate(inner, Side::Experiment),
    Env (inner) => delegate(inner, Side::Experiment),
    RetiredForm (inner) => delegate(inner, Side::Config),
    ReplicatesPath { .. } => row(
        "experiment.replicates_path",
        Side::Experiment,
        "A `[fixed]` key or a `--set` names a path below `replicates`; `replicates` is one count and has no fields.",
        "The path that was written.",
    ),
    Preflight { .. } => row(
        "resolve.preflight_failed",
        Side::Environment,
        "At least one preflight step failed; every step ran and the message lists the failures.",
        "-",
    ),
}

/// The rows of every coded error of this module, in the order of the types.
#[must_use]
pub(crate) fn catalog() -> Vec<CatalogRow> {
    let tables: [&'static [CatalogRow]; 9] = [
        <ConfigError as Catalogued>::rows(),
        <PreflightError as Catalogued>::rows(),
        <SessionRefusal as Catalogued>::rows(),
        <EgressRefusal as Catalogued>::rows(),
        <PluginEnvironmentRefusal as Catalogued>::rows(),
        <GroundTruthRefusal as Catalogued>::rows(),
        <ReferenceRefusal as Catalogued>::rows(),
        <EnvRefusal as Catalogued>::rows(),
        <ResolveError as Catalogued>::rows(),
    ];
    tables
        .iter()
        .flat_map(|rows| rows.iter().copied())
        .collect()
}

/// Views a coded error as its [`Refusal`].
fn as_refusal<'e, E: Refusal>(found: &'e E) -> &'e dyn Refusal {
    found
}

/// The refusal that answers for a [`ResolveError`]: a value or format error it wraps answers with
/// its own code, side and path, and every other variant with its own.
fn resolve_answer(error: &ResolveError) -> &dyn Refusal {
    match error {
        ResolveError::Value(inner) => crate::refusal::through(inner, error),
        ResolveError::NonUtf8Path { .. }
        | ResolveError::DuplicateStep { .. }
        | ResolveError::DerivedTwice { .. }
        | ResolveError::Preflight { .. }
        | ResolveError::Session(..)
        | ResolveError::Egress(..)
        | ResolveError::PluginEnvironment(..)
        | ResolveError::GroundTruth(..)
        | ResolveError::Reference(..)
        | ResolveError::Env(..)
        | ResolveError::RetiredForm(..)
        | ResolveError::ReplicatesPath { .. }
        | ResolveError::Format(..) => error,
    }
}

/// The coded error of this module that `error` is, or `None` when it is none of them.
#[must_use]
pub(crate) fn coded<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    error
        .downcast_ref::<ConfigError>()
        .map(as_refusal)
        .or_else(|| {
            error
                .downcast_ref::<PreflightError>()
                .map(as_refusal)
                .or_else(|| error.downcast_ref::<ResolveError>().map(resolve_answer))
        })
}
