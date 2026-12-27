//! `analyze`: per-arm tables of one evaluator's outcomes and the tests between arms that differ in
//! one declared factor, as the `analysis-report/1` record. It reads the store and never writes it.

use std::path::PathBuf;

use candler_schemas::analysis::AnalysisReport;

use super::context::Context;
use super::error::OpError;
use crate::analysis::record::analysis_report;
use crate::analysis::refusal::ReportError;
use crate::analysis::report::{
    Report, ReportInput, check_factors, choose_evaluator, stored_runs, treatments_of,
};
use crate::evaluation::selection::select::read_selection;
use crate::experiment;

/// The verb the failures name.
const VERB: &str = "analyze";

/// What to analyse.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct AnalyzeOptions {
    /// The evaluator whose outcomes are analysed, as `name@version`, or a bare version when one
    /// evaluator holds it. Without it the store's one evaluator, and a store with several is
    /// refused.
    pub evaluator: Option<String>,
    /// An experiment file, relative to the context's working directory, checked against the
    /// factors the run manifests record: the call is refused when they differ. Without it the manifests' factors declare which differences
    /// between arms are the experiment's own.
    pub experiment: Option<PathBuf>,
}

/// The report of one evaluator.
///
/// ```no_run
/// use candler_core::ops::analyze::{AnalyzeOptions, analyze};
/// # use candler_core::ops::context::Context;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let mut options = AnalyzeOptions::default();
/// options.evaluator = Some("2.0.0".to_owned());
/// let report = analyze(context, &options).await?;
/// println!("{}", serde_json::to_string(&report)?);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] when the evaluator cannot be chosen, when the experiment file cannot be read,
/// when the treatment records disagree with each other or with it and when no store is named, and
/// [`OpError::Failed`] when the store cannot be read or the report cannot be computed.
pub async fn analyze(
    context: &Context,
    options: &AnalyzeOptions,
) -> Result<AnalysisReport, OpError> {
    let store = context.open_store(VERB).await?;
    let selection = read_selection(&store).map_err(|e| OpError::failed(VERB, e))?;
    let evaluator =
        choose_evaluator(&selection, options.evaluator.as_deref()).map_err(OpError::refused_by)?;
    let treatments = options
        .experiment
        .as_deref()
        .map(|path| {
            let unreadable = |detail: String| {
                OpError::refused_by(ReportError::ExperimentUnreadable {
                    file: path.display().to_string(),
                    detail,
                })
                .with_file(path)
            };
            experiment::read(&context.cwd.join(path))
                .map_err(|e| unreadable(e.to_string()))?
                .map(|file| treatments_of(&file))
                .map_err(|e| unreadable(e.to_string()))
        })
        .transpose()?;
    let (runs, unsealed) = stored_runs(&store).map_err(|e| OpError::failed(VERB, e))?;
    check_factors(&runs, treatments.as_deref()).map_err(OpError::refused_by)?;
    let report = Report::build(ReportInput {
        selection,
        evaluator,
        runs,
        unsealed,
    })
    .map_err(|e| OpError::failed(VERB, e))?;
    analysis_report(&report).map_err(|e| OpError::failed(VERB, e))
}
