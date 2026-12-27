//! `show`: the current outcomes of a store, counted, or as the rates of one evaluator.

use candler_schemas::listing::{Rates, ShowCounts};

use super::context::Context;
use super::error::OpError;
use crate::analysis::report::{check_evaluator_text, evaluator_of};
use crate::evaluation::selection::rates::{rates_record, show_counts};
use crate::evaluation::selection::select::{Selection, read_selection};

/// The verb the failures name.
const VERB: &str = "show";

/// The outcome selection of the context's store; a malformed `evaluator` is refused before the
/// store is opened.
async fn selection(context: &Context, evaluator: Option<&str>) -> Result<Selection, OpError> {
    if let Some(text) = evaluator {
        check_evaluator_text("--evaluator", text).map_err(OpError::refused_by)?;
    }
    let store = context.open_store(VERB).await?;
    read_selection(&store).map_err(|e| OpError::failed(VERB, e))
}

/// The current outcomes counted per evaluator and status. `evaluator`, as `name@version` or a bare
/// version one evaluator holds, counts that one only; without it every evaluator is counted.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::show::show;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let evaluator = None; // every evaluator
/// let counts = show(context, evaluator).await?;
/// println!("{}", serde_json::to_string(&counts)?);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] for a malformed `name@version`, for a bare version that does not name one
/// evaluator of the store and when no store is named, and [`OpError::Failed`] when the store
/// cannot be read.
pub async fn show(context: &Context, evaluator: Option<&str>) -> Result<ShowCounts, OpError> {
    let selection = selection(context, evaluator).await?;
    let wanted = evaluator
        .map(|text| evaluator_of(&selection, "--evaluator", Some(text)))
        .transpose()?;
    Ok(show_counts(&selection, wanted.as_ref()))
}

/// The gate and quality rates of each cell under one evaluator: `evaluator`, as `name@version` or
/// a bare version one evaluator holds, and without it the one evaluator the store holds.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::show::rates;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let evaluator = Some("eval@1.0.0");
/// let rates = rates(context, evaluator).await?;
/// println!("{}", serde_json::to_string(&rates)?);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`show`], and [`OpError::Coded`] when no evaluator is given and the store holds
/// none or several.
pub async fn rates(context: &Context, evaluator: Option<&str>) -> Result<Rates, OpError> {
    let selection = selection(context, evaluator).await?;
    let evaluator = evaluator_of(&selection, "--evaluator", evaluator)?;
    Ok(rates_record(&selection, &evaluator))
}
