//! `resolve`: what an experiment resolves to, or why it does not.
//!
//! The operation runs the foreground preflight of running an experiment, with the secrets step
//! and the gateway step added, and then stops: it starts no job and no agent and makes no job
//! directory. Like every foreground check, it writes the build contexts and the control directory
//! under the store's root.
//! Every failure is collected: the failed checks and errors of the preflight, and the entries of
//! `plugins.dirs` that are not directories. Each failure has a check id, which is
//! `<step>.<check>` for a check, `<step>.error` for a step that returned an error, and
//! `plugins.dir_missing` for a directory. The ids are check ids, not the codes of
//! `docs/contract/codes.toml`.
//!
//! The values are those of the experiment before its agent inputs are stored: the declared inputs
//! are not stored here, so the setting `request.inputs` that running adds from them is not among
//! the values.

use std::io;
use std::sync::Arc;

use candler_schemas::listing::{ResolutionFailure, ResolutionReport, ResolutionReportTag};
use candler_schemas::primitives::FieldPath;

use super::context::{Context, Outcome};
use super::error::OpError;
use crate::experiment::request::{ExperimentRequest, request_settings, requested_harness};
use crate::jobs::orchestrate::session::EnvSecrets;
use crate::resolve::foreground::foreground;
use crate::resolve::preflight::{self, ResolveError};
use crate::resolve::steps::gateway::register_gateway_step;
use crate::resolve::steps::ground_truth::GroundTruth;
use crate::resolve::steps::secrets::register_secret_step;
use crate::runner::plan::{Levels, check_cells};
use crate::runner::references::resolve_each;
use crate::supervise::{Discard, EventSink, Supervisor};

/// The verb the failures name.
const VERB: &str = "resolve";

/// Resolves the experiment of `request`. The record holds every value and setting with its
/// source, or every failure; a record of failures comes with the error that says so.
///
/// The values are those of the first tuple of reference-factor levels; the settings are the same
/// under every tuple. [`Context::store`], when set, is the explicit value of `store.root`.
///
/// ```no_run
/// use candler_core::experiment::request::ExperimentRequest;
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::resolve::resolve;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let request = ExperimentRequest {
///     experiment: "experiments/first.toml".into(),
///     overrides: vec![("replicates".parse()?, "3".to_owned())],
/// };
/// let outcome = resolve(context, &request).await?;
/// println!("{}", serde_json::to_string(&outcome.record)?);
/// // what failed comes beside the record of what was done
/// if let Some(error) = outcome.error {
///     return Err(error.into());
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] when the file or an override is refused, when the harness is unknown, when
/// no store is named and when a cell is refused, and [`OpError::Failed`] when the configuration
/// cannot be read, the store's root cannot be written or docker cannot be used. None of these has
/// a record.
pub async fn resolve(
    context: &Context,
    request: &ExperimentRequest,
) -> Result<Outcome<ResolutionReport>, OpError> {
    let (file, experiment_dir) = request.read(&context.cwd)?;
    let config = context.config(VERB)?;
    let root = context.store_root_from(VERB, &config).await?;
    let mut input = request_settings(
        VERB,
        &file,
        experiment_dir.as_path(),
        &request.overrides,
        &context.cwd,
    )?;
    if let Some(explicit) = &context.store {
        let path: FieldPath = "store.root".parse().map_err(|e| OpError::failed(VERB, e))?;
        input = input
            .explicit_path(&config, path, explicit)
            .map_err(|e| OpError::failed(VERB, e))?;
    }
    let driver = context
        .harnesses
        .driver(&requested_harness(&input)?)
        .map_err(OpError::refused_by)?;
    // no input is declared to the store, so there is no ground truth to check
    let services = foreground(
        VERB,
        Arc::clone(&config),
        &root,
        &driver,
        GroundTruth::default(),
    )?;
    let supervisor = {
        // TRAIT_OBJECT: the check belongs to no job and reports no event
        let sink: Arc<dyn EventSink> = Arc::new(Discard);
        Arc::new(Supervisor::new(sink))
    };
    let present = EnvSecrets::new(file.secrets()).present();
    let pins = Arc::clone(&services.pins);
    let resolver = register_secret_step(services.resolver, file.secrets().to_vec(), present)
        .and_then(|resolver| register_gateway_step(resolver, supervisor))
        .map_err(|e| OpError::failed(VERB, e))?;

    let mut failures = config.plugin_dir_failures();
    let each = match resolve_each(&file, experiment_dir.as_path(), &resolver, &input).await {
        Ok(each) => each,
        Err(ResolveError::Preflight { reports, errors }) => {
            failures.extend(preflight::every_failure(&reports, &errors));
            let error = OpError::refused_by(ResolveError::Preflight { reports, errors });
            return Ok(failed(failures, error));
        }
        Err(other) => return Err(OpError::refused_by(other)),
    };
    if !failures.is_empty() {
        let error = OpError::refused(format!("{} check(s) failed", failures.len()));
        return Ok(failed(failures, error));
    }
    let planned = Levels::from(each.as_slice()).with_store(&pins);
    check_cells(&file, planned, driver.as_ref()).map_err(OpError::refused_by)?;
    // an experiment has a cell, since a factor with no level is refused, and so a resolution
    let Some(first) = each.into_iter().next() else {
        let none = io::Error::other("the experiment has no cell to resolve");
        return Err(OpError::failed(VERB, none));
    };
    let resolution = first.resolution;
    let preflight = resolution
        .preflight
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| OpError::failed(VERB, e))?;
    Ok(Outcome {
        record: ResolutionReport::Resolved {
            schema: ResolutionReportTag,
            values: resolution.values,
            settings: resolution.settings,
            sources: resolution.sources,
            preflight,
        },
        error: None,
    })
}

/// The answer of a resolution that some check failed.
fn failed(failures: Vec<ResolutionFailure>, error: OpError) -> Outcome<ResolutionReport> {
    Outcome {
        record: ResolutionReport::Failed {
            schema: ResolutionReportTag,
            failures,
        },
        error: Some(error),
    }
}
