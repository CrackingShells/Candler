//! The refusal codes of the errors of the operations.
//!
//! One `refusal_table!` call per error type: a variant without a row does not compile. The `when`
//! and `at` sentences are written for a coding agent, because the contract pages' tables of
//! refusals are generated from them. `docs/contract/codes.toml` registers the codes, and a test
//! checks the two against each other.

use std::error::Error;

use candler_schemas::refusal::{CatalogRow, Catalogued, Refusal, RefusalCode, Side};
use candler_schemas::refusal_table;

use crate::ops::error::{Carried, OpError};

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
    <OpError as Catalogued>::rows().to_vec()
}

/// `error` as the refusal it answers with, when it is an [`OpError`] that holds one or is
/// Candler's own.
pub(crate) fn coded<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    let error = error.downcast_ref::<OpError>()?;
    match error {
        OpError::Coded { .. } | OpError::JobFailed(_) => error.carried_refusal(),
        // the walk goes on to the cause, which names the refusal
        OpError::Failed { .. } => None,
        OpError::Refused { .. } | OpError::Runtime { .. } => Some(error),
    }
}
