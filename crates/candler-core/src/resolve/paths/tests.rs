//! Guards of what a cell is read as setting, and of the refusal of a setting a driver refuses.

use candler_harness::driver::{DriverError, HarnessDriver, Plan, Target};
use candler_harness::reader::TraceReader;
use candler_harness::spec::{
    AgentSetting, Answer, BaseImage, Cell, CheckVerdict, CollectSpec, CommandSpec, DriverFact,
    EffortLevel, HarnessId, Observed, ProcessExit, StopSpec, Workspace,
};
use candler_schemas::primitives::FieldPath;
use candler_schemas::raw::StreamName;
use candler_schemas::trace::{EndedBy, Session};
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::{Value, json};

use super::{refuse_unanswered, settings_set_by};
use crate::resolve::layers::is_known_path;

/// The cell values of `entries`, as a resolved cell holds them.
fn values_of(entries: &[(&str, Value)]) -> Vec<ResolvedValue> {
    entries
        .iter()
        .map(|(path, value)| {
            ResolvedValue::recorded(
                path.parse::<FieldPath>().expect("a field path"),
                JsonValue::new(value.clone()).expect("a JSON value"),
            )
        })
        .collect()
}

/// A driver that refuses the effort `max` and maps every other setting, and does nothing else.
struct Fake;

impl HarnessDriver for Fake {
    fn id(&self) -> HarnessId {
        HarnessId::new("fake".parse().expect("a name"))
    }
    fn answer(&self, setting: AgentSetting) -> Answer {
        if setting == AgentSetting::Effort(EffortLevel::Max) {
            Answer::Refused {
                reason: "the fake has no max effort",
            }
        } else {
            Answer::Mapped {
                construct: "a flag",
            }
        }
    }
    fn supported(&self) -> semver::VersionReq {
        unreachable!("the check reads only the id and the answers")
    }
    fn version_probe(&self) -> CommandSpec {
        unreachable!("the check reads only the id and the answers")
    }
    fn parse_version(&self, _output: &[u8]) -> Result<semver::Version, DriverError> {
        unreachable!("the check reads only the id and the answers")
    }
    fn config_check(&self, _plan: &Plan) -> Option<CommandSpec> {
        unreachable!("the check reads only the id and the answers")
    }
    fn read_config_check(&self, _output: &[u8]) -> CheckVerdict {
        unreachable!("the check reads only the id and the answers")
    }
    fn workspace_instruction_file(&self) -> &'static str {
        unreachable!("the check reads only the id and the answers")
    }
    fn fact(&self, _fact: DriverFact) -> Answer {
        unreachable!("the check reads only the id and the answers")
    }
    fn plan(&self, _cell: &Cell<'_>, _workspace: &Workspace<'_>) -> Result<Plan, DriverError> {
        unreachable!("the check reads only the id and the answers")
    }
    fn layout(&self, _path: &FieldPath) -> Option<Target> {
        unreachable!("the check reads only the id and the answers")
    }
    fn base_image(&self) -> BaseImage {
        unreachable!("the check reads only the id and the answers")
    }
    fn detect(&self, _sample: &[u8]) -> Option<semver::Version> {
        unreachable!("the check reads only the id and the answers")
    }
    fn stop(&self) -> StopSpec {
        unreachable!("the check reads only the id and the answers")
    }
    fn live_reader(&self) -> Option<Box<dyn TraceReader>> {
        unreachable!("the check reads only the id and the answers")
    }
    fn offline_reader(
        &self,
        _stream: &StreamName,
        _servers: &[String],
    ) -> Option<Box<dyn TraceReader>> {
        unreachable!("the check reads only the id and the answers")
    }
    fn classify_exit(&self, _exit: &ProcessExit, _sessions: &[Session]) -> EndedBy {
        unreachable!("the check reads only the id and the answers")
    }
    fn classify_end(
        &self,
        _exit: &ProcessExit,
        _sessions: &[Session],
        _observed: &Observed,
    ) -> EndedBy {
        unreachable!("the check reads only the id and the answers")
    }
    fn collect(&self, _workspace: &Workspace<'_>, _observed: &Observed) -> Vec<CollectSpec> {
        unreachable!("the check reads only the id and the answers")
    }
}

/// Guards: silent acceptance — an effort that names no level and a permission mode that names no
/// mode are refused when the keys a cell sets are read, each with the code `experiment.cell_value_invalid`
/// and the pointer of its key. Oracle: the codes and pointers written by hand from the leaf
/// `silent_acceptance`. Bite: read an unknown effort or mode as "not set" in `settings_set_by`.
#[test]
fn an_effort_or_a_mode_that_names_nothing_is_refused_when_the_settings_are_read() {
    for (entries, pointer) in [
        (vec![("model.effort", json!("turbo"))], "/model/effort"),
        (vec![("permission_mode", json!("yolo"))], "/permission_mode"),
    ] {
        let values = values_of(&entries);
        let error = settings_set_by(&Cell::new(&values)).expect_err("the value is refused");
        let found = crate::refusal::find(&error).expect("a coded refusal");
        assert_eq!(found.code().as_str(), "experiment.cell_value_invalid");
        assert_eq!(found.path().as_deref(), Some(pointer));
    }
}

/// Guards: R01 §Harness drivers — a cell that sets something the driver answers `Refused` is
/// refused before the driver plans, with the setting's pointer in the experiment file, the
/// driver's id and the driver's reason; a cell that sets only what the driver maps, and an empty
/// cell, are not. Oracle: the message and pointer written by hand, over a driver that refuses one
/// setting. Bite: drop the `Refused` arm of `refuse_unanswered`, or name the wrong harness.
#[test]
fn a_setting_the_driver_refuses_is_refused_with_its_pointer_id_and_reason() {
    let refused = values_of(&[("model.effort", json!("max"))]);
    let error = refuse_unanswered(&Fake, &Cell::new(&refused)).expect_err("max is refused");
    let found = crate::refusal::find(&error).expect("a coded refusal");
    assert_eq!(found.code().as_str(), "experiment.setting_unsupported");
    assert_eq!(found.path().as_deref(), Some("/fixed/model.effort"));
    assert_eq!(
        error.to_string(),
        "fake cannot honour /fixed/model.effort: the fake has no max effort"
    );

    let mapped = values_of(&[("model.effort", json!("low"))]);
    assert!(refuse_unanswered(&Fake, &Cell::new(&mapped)).is_ok());
    assert!(refuse_unanswered(&Fake, &Cell::new(&[])).is_ok());
}

/// Guards: a path below the per-run caps that no row names is not a known path, though the
/// `budget` family encloses it.
/// Oracle: the per-run caps are the three rows `budget.per_run.*`; `budget.per_run.wall` is
/// a misspelling of one.
#[test]
fn a_misspelt_per_run_cap_is_not_known() {
    let known = |text: &str| is_known_path(&text.parse().expect("a field path"));
    assert!(known("budget.per_run.wall_s"));
    assert!(known("budget.per_run"));
    assert!(known("budget.total.usd"));
    assert!(!known("budget.per_run.wall"));
}
