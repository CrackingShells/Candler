//! The census of a run: the tools the agent saw at its start, as the harness's driver reports them.

use candler_harness::spec::{CensusSource, InitReport, LoadedFile};
use candler_schemas::primitives::{FieldPath, NameToken};
use candler_schemas::values::{JsonValue, MeasuredValue, ValueSource};
use serde_json::Value;

/// The preflight step the census values name as their source.
const STEP: &str = "census@1";

/// Why the census could not be taken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CensusError {
    /// The harness reported no inventory.
    #[error("the harness reported no inventory")]
    NoInit,
    /// The inventory's tool list is not a list of names.
    #[error("the inventory has no usable `tools`")]
    Malformed,
    /// A census value could not be built.
    #[error("a census value is not valid: {detail}")]
    Value {
        /// What is wrong.
        detail: String,
    },
}

/// One census value.
fn measured(path: &str, value: Value) -> Result<MeasuredValue, CensusError> {
    let value_error = |detail: String| CensusError::Value { detail };
    let path = path
        .parse::<FieldPath>()
        .map_err(|error| value_error(error.to_string()))?; // BORROW: .to_string() gives owned text
    let step = STEP
        .parse::<NameToken>()
        .map_err(|error| value_error(error.to_string()))?; // BORROW: .to_string() gives owned text
    let value = JsonValue::new(value).map_err(|error| value_error(error.to_string()))?; // BORROW: .to_string() gives owned text
    Ok(MeasuredValue::new(path, value, ValueSource::derived(step)))
}

/// The label a census records for a source other than the harness's own init event, which
/// records none: a record without `census.source` is the harness's own.
const fn source_label(source: CensusSource) -> Option<&'static str> {
    match source {
        CensusSource::Harness => None,
        CensusSource::Gateway => Some("gateway"),
        CensusSource::Collected => Some("collected"),
        // EXPLICIT: a source this core does not know is labelled, never taken for the harness's
        _ => Some("other"),
    }
}

/// The census values of a run, from the inventory its harness reported: `census.tools`, as the
/// harness lists them, and `census.init_tools`, the tool names sorted and deduplicated. An
/// inventory the gateway or a collected command observed also records `census.source`, so that the
/// verdict never takes it for the harness's own.
///
/// # Errors
/// [`CensusError::NoInit`] when the harness reported no inventory, which records nothing, and
/// [`CensusError::Malformed`] when the inventory's `tools` is not a list of names.
pub fn census(init: Option<&InitReport>) -> Result<Vec<MeasuredValue>, CensusError> {
    let init = init.ok_or(CensusError::NoInit)?;
    let tools = init.tools.as_array().ok_or(CensusError::Malformed)?;
    let mut names: Vec<String> = Vec::new();
    for tool in tools {
        // BORROW: `.as_str()` borrows the text of the JSON string
        let name = tool.as_str().ok_or(CensusError::Malformed)?;
        names.push(name.to_owned()); // BORROW: .to_owned() gives the sorted list its own names
    }
    names.sort();
    names.dedup();
    let mut values = vec![measured("census.tools", init.tools.clone())?]; // BORROW: .clone() keeps the harness's list
    values.push(measured(
        "census.init_tools",
        Value::Array(names.into_iter().map(Value::String).collect()),
    )?);
    if let Some(label) = source_label(init.source) {
        values.push(measured("census.source", Value::String(label.to_owned()))?); // BORROW: .to_owned() gives the value its own text
    }
    Ok(values)
}

/// The census value `census.instructions` of a run: the instruction files its harness loaded, each
/// as `{path, scope}` with scope `user` or `project`, in the order the harness loaded them. A run
/// whose harness showed no loaded file records none: the value is unrecorded, never an empty list.
///
/// # Errors
/// [`CensusError::Value`] when the value cannot be built.
pub(crate) fn census_instructions(
    loaded: &[LoadedFile],
) -> Result<Option<MeasuredValue>, CensusError> {
    if loaded.is_empty() {
        return Ok(None);
    }
    let value = serde_json::to_value(loaded).map_err(|error| CensusError::Value {
        detail: error.to_string(), // BORROW: .to_string() gives owned text
    })?;
    measured("census.instructions", value).map(Some)
}
