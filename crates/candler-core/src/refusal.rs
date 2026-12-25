//! The catalogue of the refusals an author can cause, and the walk that finds the one an error
//! carries.
//!
//! [`catalog`] lists one [`CatalogRow`] per variant of every error type that implements
//! [`Refusal`]: the schemas' types, the core's and the harness interface's. [`find`] walks an
//! error's chain of causes to the first of those types, so a caller that holds a boxed error
//! learns its code, side and path without knowing which verb raised it.

use std::error::Error;

use candler_schemas::refusal::{CatalogRow, Refusal, RefusalCode, RefusalRecord, Side};

/// The rows of every coded error, in the order of the modules: the schemas', then the core's by
/// module, then the harness interface's.
#[must_use]
pub fn catalog() -> Vec<CatalogRow> {
    let mut rows = candler_schemas::refusal::catalog();
    rows.extend(document_value_rows());
    rows.extend(
        <crate::analysis::refusal::ReportError as candler_schemas::refusal::Catalogued>::rows()
            .iter()
            .copied(),
    );
    rows.extend(crate::evaluation::refusal::catalog());
    rows.extend(crate::experiment::refusal::catalog());
    rows.extend(crate::frames::refusal::catalog());
    rows.extend(crate::import::refusal::catalog());
    #[cfg(unix)]
    rows.extend(crate::isolation::refusal::catalog());
    #[cfg(unix)]
    rows.extend(crate::jobs::refusal::catalog());
    rows.extend(crate::manifest::refusal::catalog());
    #[cfg(unix)]
    rows.extend(crate::ops::refusal::catalog());
    rows.extend(crate::resolve::refusal::catalog());
    #[cfg(unix)]
    rows.extend(crate::runner::refusal::catalog());
    rows.extend(crate::store::refusal::catalog());
    #[cfg(unix)]
    rows.extend(crate::supervise::refusal::catalog());
    rows.extend(crate::trace::refusal::catalog());
    rows.extend(candler_harness::refusal::catalog());
    rows
}

/// The first error in the chain of `error` (`error` itself, then its causes) that is a coded
/// type of the catalogue, or `None` when the chain holds none.
///
/// A type that wraps another and adds nothing hides it from the chain and answers with the
/// code and path of what it wraps, so it is found in place of it.
#[must_use]
pub fn find<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    let mut current: Option<&'e (dyn Error + 'static)> = Some(error);
    while let Some(link) = current {
        if let Some(found) = coded(link) {
            return Some(found);
        }
        current = link.source();
    }
    None
}

/// The record of `error`: the code, side and path the walk of causes finds in it, or the fallback
/// code `candler.internal` when it finds none, its message and the messages of its causes.
///
/// This is the one builder of a `refusal/1` record. A job that an error ended writes what it
/// returns to `refusal.json`, and the evaluation engine attaches it to each request it refused, so
/// the two never disagree on a code, side or path.
#[must_use]
pub fn record_of(error: &(dyn Error + 'static)) -> RefusalRecord {
    let message = error.to_string();
    let record = match find(error) {
        Some(found) => {
            let record = RefusalRecord::new(found.code(), found.side(), message);
            match found.path() {
                Some(pointer) => record.clone().at_path(pointer).unwrap_or(record),
                None => record,
            }
        }
        None => fallback(message),
    };
    let mut causes = Vec::new();
    let mut source = error.source();
    while let Some(cause) = source {
        causes.push(cause.to_string());
        source = cause.source();
    }
    record.with_causes(causes)
}

/// The record of a failure that holds no coded error: the code `candler.internal`, side Candler,
/// and `message`. [`record_of`] builds on it, so a job and a request share the one fallback.
#[must_use]
pub fn fallback(message: String) -> RefusalRecord {
    RefusalRecord::new(
        RefusalCode::from_checked("candler.internal"),
        Side::Candler,
        message,
    )
}

/// The refusal that answers for `inner`: what the walk of causes finds from it, or `inner` itself
/// when the walk finds nothing.
pub(crate) fn answer_of<E: Error + Refusal + 'static>(inner: &E) -> &dyn Refusal {
    find(inner).unwrap_or(inner)
}

/// Gives an error type that wraps others its [`Refusal`] impl and its [`CatalogRow`]s from one
/// table, like `refusal_table!` of the schemas crate, with the answer of a wrapper that follows
/// its cause, so the pair of the impl is the one the walk of causes finds.
///
/// Three kinds of row:
/// - `row(code, side, when, at)`: a variant with a code of its own;
/// - `delegate(inner, side)`: a variant that only wraps `inner`, and answers with the code, the
///   side and the path of what the walk of causes finds from it. The `side` is the best single
///   answer, for the contract pages' tables;
/// - `value(inner, code, side, when)`: a variant that wraps a format error. It answers with
///   its own `code` and `side`, which name the document the value came from, unless the cause
///   blames Candler: then it answers with the cause's own code and side.
///
/// Every pair a wrapper gives is then a row of `docs/contract/codes.toml`.
macro_rules! wrapper_table {
    (
        $enum:ident, path = $path:path;
        $( $variant:ident $( $shape:tt )? => $kind:ident $args:tt ),+ $(,)?
    ) => {
        const _: () = { $( $crate::refusal::wrapper_table!(@check $kind $args); )+ };

        impl ::candler_schemas::refusal::Refusal for $enum {
            fn code(&self) -> ::candler_schemas::refusal::RefusalCode {
                match self {
                    $( Self::$variant $( $shape )? => $crate::refusal::wrapper_table!(@code $kind $args), )+
                }
            }

            fn side(&self) -> ::candler_schemas::refusal::Side {
                match self {
                    $( Self::$variant $( $shape )? => $crate::refusal::wrapper_table!(@side $kind $args), )+
                }
            }

            fn path(&self) -> ::core::option::Option<::std::string::String> {
                $path(self)
            }
        }

        impl ::candler_schemas::refusal::Catalogued for $enum {
            fn rows() -> &'static [::candler_schemas::refusal::CatalogRow] {
                &[ $( $crate::refusal::wrapper_table!(@row $enum, $variant, $kind $args), )+ ]
            }
        }
    };
    (@check row ($code:literal, $side:expr, $when:literal, $at:literal $(,)?)) => {
        assert!(::candler_schemas::refusal::is_valid_code($code), "a refusal code is `<surface>.<reason>` in lower case");
    };
    (@check delegate ($inner:ident, $side:expr)) => {};
    (@check value ($inner:ident, $code:literal, $side:expr, $when:literal $(,)?)) => {
        assert!(::candler_schemas::refusal::is_valid_code($code), "a refusal code is `<surface>.<reason>` in lower case");
    };
    (@code row ($code:literal, $side:expr, $when:literal, $at:literal $(,)?)) => {
        ::candler_schemas::refusal::RefusalCode::from_checked($code)
    };
    (@code delegate ($inner:ident, $side:expr)) => {
        $crate::refusal::answer_of($inner).code()
    };
    (@code value ($inner:ident, $code:literal, $side:expr, $when:literal $(,)?)) => {{
        let found = $crate::refusal::answer_of($inner);
        if found.side() == ::candler_schemas::refusal::Side::Candler {
            found.code()
        } else {
            ::candler_schemas::refusal::RefusalCode::from_checked($code)
        }
    }};
    (@side row ($code:literal, $side:expr, $when:literal, $at:literal $(,)?)) => {
        $side
    };
    (@side delegate ($inner:ident, $side:expr)) => {
        $crate::refusal::answer_of($inner).side()
    };
    (@side value ($inner:ident, $code:literal, $side:expr, $when:literal $(,)?)) => {{
        let found = $crate::refusal::answer_of($inner);
        if found.side() == ::candler_schemas::refusal::Side::Candler {
            ::candler_schemas::refusal::Side::Candler
        } else {
            $side
        }
    }};
    (@row $enum:ident, $variant:tt, row ($code:literal, $side:expr, $when:literal, $at:literal $(,)?)) => {
        ::candler_schemas::refusal::CatalogRow {
            enum_name: ::core::stringify!($enum),
            variant: ::core::stringify!($variant),
            code: $code,
            side: $side,
            when: $when,
            at: $at,
            delegates: false,
        }
    };
    (@row $enum:ident, $variant:tt, delegate ($inner:ident, $side:expr)) => {
        ::candler_schemas::refusal::CatalogRow {
            enum_name: ::core::stringify!($enum),
            variant: ::core::stringify!($variant),
            code: "",
            side: $side,
            when: "Wraps another error and returns its code and path.",
            at: "-",
            delegates: true,
        }
    };
    (@row $enum:ident, $variant:tt, value ($inner:ident, $code:literal, $side:expr, $when:literal $(,)?)) => {
        ::candler_schemas::refusal::CatalogRow {
            enum_name: ::core::stringify!($enum),
            variant: ::core::stringify!($variant),
            code: $code,
            side: $side,
            when: $when,
            at: "-",
            delegates: false,
        }
    };
}

pub(crate) use wrapper_table;

/// The refusal that answers for a variant of `wrapper` that only wraps `inner`: what the walk of
/// causes finds from `inner`, with the code, the side and the path of the cause, or `wrapper`
/// when the walk finds nothing. A cause that blames Candler answers as it is, with its own code
/// and the side `candler`.
///
/// Every record then carries a code with the side `codes.toml` registers for it. A wrapper of a
/// `FormatError`, which is a check of a value with no context, is not one of these: it has a
/// row of its own, with the code and the side of the document the value came from.
///
/// Each module's `coded` hands the walk a wrapper's inner error through this function. Asking a
/// wrapper for its `side` directly still gives the side of its table row.
pub(crate) fn through<'e, E: Error + 'static>(
    inner: &'e E,
    wrapper: &'e dyn Refusal,
) -> &'e dyn Refusal {
    find(inner).unwrap_or(wrapper)
}

/// A refusal of a wrapper of the schemas crate that has a code of its own: the schemas' impl of
/// the wrapper answers with the code of the value it wraps, which says nothing of the document
/// the value was read from. It names no place in a document.
struct DocumentValue {
    /// The code, `<surface>.value_invalid`.
    code: &'static str,
    /// The side of the document.
    side: Side,
}

impl Refusal for DocumentValue {
    fn code(&self) -> candler_schemas::refusal::RefusalCode {
        candler_schemas::refusal::RefusalCode::from_checked(self.code)
    }

    fn side(&self) -> Side {
        self.side
    }

    fn path(&self) -> Option<String> {
        None
    }
}

/// The refusal that answers for a wrapper of the format error `inner`: the wrapper's own
/// `document` refusal, unless the cause blames Candler, which then answers as it is.
fn document_value<'e>(
    inner: &'e candler_schemas::primitives::FormatError,
    document: &'static DocumentValue,
) -> &'e dyn Refusal {
    let found = answer_of(inner);
    if found.side() == Side::Candler {
        found
    } else {
        document
    }
}

/// The refusal of an experiment record that holds a value of the wrong form.
static EXECUTION_VALUE: DocumentValue = DocumentValue {
    code: "experiment.value_invalid",
    side: Side::Experiment,
};

/// The refusal of an outcome record that holds a value of the wrong form.
static OUTCOME_VALUE: DocumentValue = DocumentValue {
    code: "outcome.value_invalid",
    side: Side::Plugin,
};

/// The rows of the two schemas wrappers that [`EXECUTION_VALUE`] and [`OUTCOME_VALUE`] answer for.
fn document_value_rows() -> [CatalogRow; 2] {
    let row = |enum_name, found: &DocumentValue, when| CatalogRow {
        enum_name,
        variant: "Format",
        code: found.code,
        side: found.side,
        when,
        at: "-",
        delegates: false,
    };
    [
        row(
            "ExecutionError",
            &EXECUTION_VALUE,
            "A value of an experiment record has the wrong form for what it names, such as a name with a space.",
        ),
        row(
            "OutcomeError",
            &OUTCOME_VALUE,
            "A value of an outcome record has the wrong form for what it names, such as a name with a space.",
        ),
    ]
}

/// The coded type of the catalogue that `error` is, or `None` when it is none of them.
fn coded<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    if let Some(found) = schemas_coded(error) {
        return Some(found);
    }
    if let Some(found) = error.downcast_ref::<crate::analysis::refusal::ReportError>() {
        return Some(as_refusal(found));
    }
    if let Some(found) = crate::evaluation::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::experiment::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::frames::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::import::refusal::coded(error) {
        return Some(found);
    }
    #[cfg(unix)]
    if let Some(found) = crate::ops::refusal::coded(error) {
        return Some(found);
    }
    #[cfg(unix)]
    if let Some(found) = crate::isolation::refusal::coded(error) {
        return Some(found);
    }
    #[cfg(unix)]
    if let Some(found) = crate::jobs::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::manifest::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::resolve::refusal::coded(error) {
        return Some(found);
    }
    #[cfg(unix)]
    if let Some(found) = crate::runner::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::store::refusal::coded(error) {
        return Some(found);
    }
    #[cfg(unix)]
    if let Some(found) = crate::supervise::refusal::coded(error) {
        return Some(found);
    }
    if let Some(found) = crate::trace::refusal::coded(error) {
        return Some(found);
    }
    candler_harness::refusal::coded(error)
}

/// The coded type of the schemas crate that `error` is, or `None`.
fn schemas_coded<'e>(error: &'e (dyn Error + 'static)) -> Option<&'e dyn Refusal> {
    use candler_schemas::canonical::CanonicalError;
    use candler_schemas::evaluation::{EvaluationError, VersionMismatch};
    use candler_schemas::execution::ExecutionError;
    use candler_schemas::outcome::OutcomeError;
    use candler_schemas::primitives::FormatError;
    use candler_schemas::values::ValuesError;

    if let Some(found) = error.downcast_ref::<ExecutionError>() {
        return Some(execution_answer(found));
    }
    if let Some(found) = error.downcast_ref::<EvaluationError>() {
        return Some(evaluation_answer(found));
    }
    if let Some(found) = error.downcast_ref::<OutcomeError>() {
        return Some(outcome_answer(found));
    }
    if let Some(found) = error.downcast_ref::<ValuesError>() {
        return Some(values_answer(found));
    }
    error
        .downcast_ref::<FormatError>()
        .map(as_refusal)
        .or_else(|| error.downcast_ref::<CanonicalError>().map(as_refusal))
        .or_else(|| error.downcast_ref::<VersionMismatch>().map(as_refusal))
}

/// The refusal that answers for an [`ExecutionError`]: a format error it wraps answers with the
/// code of the document unless the cause blames Candler, and a values or canonical error with its
/// own code, side and path.
fn execution_answer(error: &candler_schemas::execution::ExecutionError) -> &dyn Refusal {
    use candler_schemas::execution::ExecutionError;
    if let ExecutionError::Format(inner) = error {
        document_value(inner, &EXECUTION_VALUE)
    } else if let ExecutionError::Values(inner) = error {
        through(inner, error)
    } else if let ExecutionError::Canonical(inner) = error {
        through(inner, error)
    } else {
        error
    }
}

/// The refusal that answers for an [`EvaluationError`]: a canonical error it wraps answers with
/// its own code, side and path.
fn evaluation_answer(error: &candler_schemas::evaluation::EvaluationError) -> &dyn Refusal {
    use candler_schemas::evaluation::EvaluationError;
    if let EvaluationError::Canonical(inner) = error {
        through(inner, error)
    } else {
        error
    }
}

/// The refusal that answers for an [`OutcomeError`]: a format error it wraps answers with the code
/// of the document.
fn outcome_answer(error: &candler_schemas::outcome::OutcomeError) -> &dyn Refusal {
    use candler_schemas::outcome::OutcomeError;
    if let OutcomeError::Format(inner) = error {
        document_value(inner, &OUTCOME_VALUE)
    } else {
        error
    }
}

/// The refusal that answers for a [`ValuesError`]: a canonical error it wraps answers with its
/// own code, side and path.
fn values_answer(error: &candler_schemas::values::ValuesError) -> &dyn Refusal {
    use candler_schemas::values::ValuesError;
    if let ValuesError::Canonical(inner) = error {
        through(inner, error)
    } else {
        error
    }
}

/// Views a coded error as its [`Refusal`].
fn as_refusal<'e, E: Refusal>(found: &'e E) -> &'e dyn Refusal {
    found
}

#[cfg(test)]
mod tests;
