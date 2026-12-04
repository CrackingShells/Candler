//! The reference pin step: each reference of a cell becomes its pin.
//!
//! A reference is a table at a path that takes one ([`takes_reference`](candler_schemas::execution::takes_reference)); no key makes a table a
//! reference. The step pins each through the plan's [`PinStore`] and derives the pin at the
//! reference's own path, with the absolute `source` as where the value was read from, so the
//! source is in `sources[]` and never in the hashed values. It also checks that every `ref:` entry
//! of the build settings names a reference the cell holds.
//!
//! `reference_pin@1` runs after the plug-in environment step (a fragment's `ref:` entries are in
//! the values by then), and before every step that reads a reference. No step before it reads a
//! value at a path that takes a reference; after it, the cell holds the pin and never the raw
//! reference.

use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::Arc;

use candler_schemas::execution::{RefEntry, Reference, paths};
use candler_schemas::primitives::{FieldPath, FormatError, NameToken};
use candler_schemas::values::JsonValue;
use futures::future::BoxFuture;
use serde_json::Value;

use super::image::{fragment_of, requirement_entries};
use crate::resolve::preflight::{
    CheckResult, PreflightError, PreflightStep, ResolveContext, StepReport,
};
use crate::resolve::reference::{PinError, PinStore, references_in};

/// The name of the step.
pub const STEP_NAME: &str = "reference_pin@1";

/// The check that names a `ref:` entry with no reference at its path.
pub const CHECK_ABSENT: &str = "reference_absent@1";

/// The check that names a reference whose source is not a local directory.
pub const CHECK_NOT_LOCAL: &str = "reference_source_not_local@1";

/// Why a reference is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ReferenceRefusal {
    /// A `ref:` entry names a path at which the cell holds no reference.
    #[error("{detail}")]
    Absent {
        /// The entry and the path, for the author of the experiment.
        detail: String,
    },
    /// A reference names a source with a URL scheme.
    #[error("{detail}")]
    NotLocal {
        /// The reference's path and source, for the author of the experiment.
        detail: String,
    },
}

impl ReferenceRefusal {
    /// The refusal of a reference at `path` whose `source` is not a local directory. The step and
    /// the planner's pre-pass both refuse a URL with this, so the cause has one message.
    #[must_use]
    pub fn not_local(path: &FieldPath, source: &str) -> Self {
        Self::NotLocal {
            detail: format!(
                "the reference at `{path}` names the source `{source}`, which is not a local directory: Candler fetches nothing; clone it and give its local directory as `source`"
            ),
        }
    }

    /// The refusal a failed check of the step stands for, when `check` names one.
    #[must_use]
    pub fn from_check(check: &str, detail: &str) -> Option<Self> {
        let detail = detail.to_owned(); // BORROW: the refusal owns the detail
        match check {
            CHECK_ABSENT => Some(Self::Absent { detail }),
            CHECK_NOT_LOCAL => Some(Self::NotLocal { detail }),
            // EXHAUSTIVE: any other check belongs to another step, which this refusal does not stand for
            _ => None,
        }
    }
}

fn failed(detail: String) -> PreflightError {
    PreflightError::Failed { detail }
}

/// Pins every reference of a cell and checks its `ref:` entries.
pub struct ReferencePinStep {
    name: NameToken,
    pins: Arc<PinStore>,
}

impl ReferencePinStep {
    /// A step pinning through `pins`. `register_m2b_steps` registers it with the store the plan's
    /// other readers share.
    ///
    /// # Errors
    /// [`FormatError`] when the step name is not a name token.
    pub fn new(pins: Arc<PinStore>) -> Result<Self, FormatError> {
        Ok(Self {
            name: NameToken::from_str(STEP_NAME)?,
            pins,
        })
    }
}

/// The `ref:` entries of the build settings: the context, and each requirement, the plug-in
/// environment's included, read as the image step reads them.
fn entries(ctx: &ResolveContext) -> Result<Vec<RefEntry>, PreflightError> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(Value::String(context)) = ctx.value_at(paths::ISOLATION_BUILD_CONTEXT)? {
        texts.push(context.clone()); // BORROW: the list owns its entries
    }
    texts.extend(requirement_entries(ctx, fragment_of(ctx).as_ref())?);
    texts
        .iter()
        .filter(|entry| entry.starts_with(paths::REFERENCE_SOURCE_PREFIX))
        .map(|entry| RefEntry::from_str(entry).map_err(|e| failed(format!("`{entry}`: {e}"))))
        .collect()
}

impl PreflightStep for ReferencePinStep {
    fn name<'a>(&'a self) -> &'a NameToken {
        &self.name
    }

    /// A reference that cannot be pinned ends the resolution there: no later step reads a raw
    /// reference, so the refusal of the pin is the only one the author sees.
    fn gate(&self) -> bool {
        true
    }

    fn run(
        &self,
        ctx: Arc<ResolveContext>,
    ) -> BoxFuture<'static, Result<StepReport, PreflightError>> {
        let pins = Arc::clone(&self.pins); // BORROW: the future owns a share of the store
        let step = self.name.clone(); // BORROW: the future owns the step name
        Box::pin(async move {
            let mut report = StepReport::new(step);
            let mut held: BTreeSet<FieldPath> = BTreeSet::new();
            for resolved in &ctx.values {
                let Some(value) = resolved.value().map(JsonValue::as_value) else {
                    continue;
                };
                for (path, table) in references_in(resolved.path(), value) {
                    if !table.is_object() {
                        continue;
                    }
                    let reference: Reference = serde_json::from_value(table) // BORROW: the reference owns the table
                        .map_err(|e| failed(format!("`{path}` is not a reference: {e}")))?;
                    match pins.pin(&reference).await {
                        Ok(pinned) => {
                            let pin = serde_json::to_value(pinned.pin())
                                .map_err(|e| failed(e.to_string()))
                                .and_then(|json| {
                                    JsonValue::new(json).map_err(|e| failed(e.to_string()))
                                })?; // BORROW: .to_string() gives owned text
                            report = report.derive_from(path.clone(), pin, reference.source); // BORROW: the report owns its path
                            held.insert(path); // BORROW: the set owns its path
                        }
                        Err(PinError::NotLocal { source }) => {
                            let detail = ReferenceRefusal::not_local(&path, &source).to_string(); // BORROW: .to_string() gives owned text
                            report = report.check(CheckResult::new(
                                NameToken::from_str(CHECK_NOT_LOCAL)
                                    .map_err(|e| failed(e.to_string()))?, // BORROW: .to_string() gives owned text
                                false,
                                detail,
                            ));
                        }
                        Err(PinError::Failed(error)) => {
                            return Err(failed(format!("the reference at `{path}`: {error}")));
                        }
                    }
                }
            }
            for entry in entries(&ctx)? {
                if !held.contains(&entry.config_path) && report.passed() {
                    report = report.check(CheckResult::new(
                        NameToken::from_str(CHECK_ABSENT).map_err(|e| failed(e.to_string()))?, // BORROW: .to_string() gives owned text
                        false,
                        format!(
                            "`{entry}` reads a reference, and the cell holds none at `{path}`: set a reference table at `{path}`",
                            path = entry.config_path
                        ),
                    ));
                }
            }
            Ok(report)
        })
    }
}
