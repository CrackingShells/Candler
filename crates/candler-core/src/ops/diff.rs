//! `diff`: the outcomes of two evaluator versions of a store, compared.

use std::path::PathBuf;

use candler_schemas::listing::DiffReport;

use super::context::Context;
use super::error::OpError;
use super::refusal::OpRefusal;
use crate::analysis::report::{check_evaluator_text, evaluator_of};
use crate::evaluation::selection::diff::{self, Equivalence};
use crate::evaluation::selection::select::read_selection;

/// The verb the failures name.
const VERB: &str = "diff";

/// What to compare.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct DiffOptions {
    /// The base evaluator, as `name@version` or a bare version one evaluator of the store holds.
    pub from: String,
    /// The compared evaluator, written like the base one.
    pub to: String,
    /// A file naming the rows excused from the comparison, relative to the context's working
    /// directory. Without it every row is compared.
    pub equivalence: Option<PathBuf>,
}

impl DiffOptions {
    /// The comparison of `from` with `to`, with no row excused.
    #[must_use]
    pub const fn new(from: String, to: String) -> Self {
        Self {
            from,
            to,
            equivalence: None,
        }
    }
}

/// The record of the comparison. A change is not an error: the record counts it.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::diff::{DiffOptions, diff};
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let options = DiffOptions::new("1.0.0".to_owned(), "2.0.0".to_owned());
/// let report = diff(context, &options).await?;
/// println!("{} changed", report.changed);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] for a malformed `name@version`, for a bare version that does not name one
/// evaluator of the store, for a refused equivalence file, when nothing was compared and when no
/// store is named, and [`OpError::Failed`] when the store cannot be read.
pub async fn diff(context: &Context, options: &DiffOptions) -> Result<DiffReport, OpError> {
    let (from, to) = (options.from.as_str(), options.to.as_str()); // BORROW: explicit .as_str()
    check_evaluator_text("--from", from).map_err(OpError::refused_by)?;
    check_evaluator_text("--to", to).map_err(OpError::refused_by)?;
    let equivalence = options
        .equivalence
        .as_deref()
        .map(|path| {
            Equivalence::load(&context.cwd, path)
                .map_err(|e| OpError::refused_by(e).with_file(path))
        })
        .transpose()?;
    let store = context.open_store(VERB).await?;
    let selection = read_selection(&store).map_err(|e| OpError::failed(VERB, e))?;
    let from = evaluator_of(&selection, "--from", Some(from))?;
    let to = evaluator_of(&selection, "--to", Some(to))?;
    let report = diff::diff(
        &selection.for_evaluator(&from),
        &selection.for_evaluator(&to),
        equivalence.as_ref(),
    );
    if report.compared == 0 {
        return Err(OpError::refused_by(OpRefusal::NothingCompared {
            from: from.to_string(),
            to: to.to_string(),
        }));
    }
    report.record().map_err(|e| OpError::failed(VERB, e))
}
