#![cfg(test)]
//! Guards for session mode: how a cell opts in, what the driver's command line holds per cell,
//! when the input of a session closes, what a session records and what the observation hooks
//! may do.
//!
//! The expected values are literals, the recorded session fixtures of the Claude Code crate, or
//! counts made by hand.

use crate::support::driver::Graced;
use candler_testkit::file_list;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use candler_core::jobs::model::JobSpec;
use candler_core::jobs::orchestrate::session::cells_of;
use candler_core::resolve::config::{Config, UserConfig};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::{ResolveError, Resolver};
use candler_core::resolve::steps::session::SessionModeStep;
use candler_core::runner::plan::{Force, PlanCtx, PlanError, PlanMode, plan_runs};
use candler_harness::driver::HarnessDriver as _;
use candler_harness::spec::{Cell, Workspace};
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_schemas::execution::ExperimentFile;
use candler_schemas::execution::paths;
use candler_schemas::primitives::FieldPath;
use candler_schemas::refusal::{Refusal, Side};
use candler_schemas::values::{JsonValue, ValueSource};
use serde_json::{Value, json};

use crate::support;
use crate::support::session_rig as rig;

fn fp(text: &str) -> FieldPath {
    text.parse().expect("a field path")
}

fn js(value: Value) -> JsonValue {
    JsonValue::new(value).expect("a JSON value")
}

/// Resolves `file` with the session step registered for a driver that is, or is not, capable.
async fn resolve(file: &[(&str, Value)], capable: bool) -> Result<Resolution, ResolveError> {
    let cwd = Path::new("/work");
    let config = Arc::new(Config::new(
        cwd.to_owned(),
        None,
        UserConfig::default(),
        Some(cwd.join("state")),
    ));
    let values = file
        .iter()
        .map(|(path, value)| (fp(path), js(value.clone())))
        .collect();
    Resolver::new(config)
        .register(Box::new(SessionModeStep::new(capable).expect("a step")))
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(FileValues::new(values)))
        .await
}

/// The value the resolution holds at `path`, and whether a preflight step derived it.
fn held(resolution: &Resolution, path: &str) -> Option<(Value, bool)> {
    let at = fp(path);
    let value = resolution
        .values
        .iter()
        .find(|value| *value.path() == at)?
        .value()?
        .as_value()
        .clone();
    let derived = resolution
        .sources
        .iter()
        .any(|entry| *entry.path() == at && matches!(entry.source(), ValueSource::Derived { .. }));
    Some((value, derived))
}

// ---------------------------------------------------------------------------------------------
// S5: opting a cell into session mode.
// ---------------------------------------------------------------------------------------------

/// One row of the resolve table: what the file writes, whether the driver can run a session,
/// and what resolves: the `runner.mode` and `runner.idle_s` of the cell with whether the idle was
/// derived, or the refusal.
/// What a resolve row expects: the mode and the idle with whether it was derived, or the refusal.
type Resolved = Result<(Option<Value>, Option<(Value, bool)>), &'static str>;

struct Row {
    name: &'static str,
    file: Vec<(&'static str, Value)>,
    capable: bool,
    expect: Resolved,
}

fn rows() -> Vec<Row> {
    let ok = |mode: Option<Value>, idle: Option<(Value, bool)>| Ok((mode, idle));
    vec![
        Row {
            name: "no runner value: the cell is headless and holds neither path",
            file: vec![("model.id", json!("m"))],
            capable: true,
            expect: ok(None, None),
        },
        Row {
            name: "no runner value on a driver without sessions",
            file: vec![("model.id", json!("m"))],
            capable: false,
            expect: ok(None, None),
        },
        Row {
            name: "explicit headless is a value of the cell",
            file: vec![("runner.mode", json!("headless"))],
            capable: false,
            expect: ok(Some(json!("headless")), None),
        },
        Row {
            name: "session in fixed: idle_s derived as 60",
            file: vec![("runner.mode", json!("session"))],
            capable: true,
            expect: ok(Some(json!("session")), Some((json!(60), true))),
        },
        Row {
            name: "session with its own idle_s keeps it",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!(5)),
            ],
            capable: true,
            expect: ok(Some(json!("session")), Some((json!(5), false))),
        },
        Row {
            name: "idle_s zero is whole seconds",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!(0)),
            ],
            capable: true,
            expect: ok(Some(json!("session")), Some((json!(0), false))),
        },
        Row {
            name: "idle_s none is accepted",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!("none")),
            ],
            capable: true,
            expect: ok(Some(json!("session")), Some((json!("none"), false))),
        },
        Row {
            name: "session on a driver without the capability",
            file: vec![("runner.mode", json!("session"))],
            capable: false,
            expect: Err("session_capable@1"),
        },
        Row {
            name: "idle_s without a mode",
            file: vec![("runner.idle_s", json!(5))],
            capable: true,
            expect: Err("idle_s_needs_session@1"),
        },
        Row {
            name: "idle_s in headless",
            file: vec![
                ("runner.mode", json!("headless")),
                ("runner.idle_s", json!(5)),
            ],
            capable: true,
            expect: Err("idle_s_needs_session@1"),
        },
        Row {
            name: "a mode that is neither",
            file: vec![("runner.mode", json!("batch"))],
            capable: true,
            expect: Err("mode_valid@1"),
        },
        Row {
            name: "a mode that is not text",
            file: vec![("runner.mode", json!(true))],
            capable: true,
            expect: Err("mode_valid@1"),
        },
        Row {
            name: "idle_s negative",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!(-1)),
            ],
            capable: true,
            expect: Err("idle_s_valid@1"),
        },
        Row {
            name: "idle_s fractional",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!(1.5)),
            ],
            capable: true,
            expect: Err("idle_s_valid@1"),
        },
        Row {
            name: "idle_s other text",
            file: vec![
                ("runner.mode", json!("session")),
                ("runner.idle_s", json!("soon")),
            ],
            capable: true,
            expect: Err("idle_s_valid@1"),
        },
    ]
}

/// Guards: M4 D1 — a cell opts into session mode by `runner.mode` alone: a cell that writes no
/// runner value gets none (headless, as before), `runner.idle_s` is derived as 60 in session
/// mode, `none` and whole seconds are kept, and a bad mode, an idle without a session, or a
/// session on a driver without the capability is refused by naming the check. Both runner paths
/// are known configuration paths.
/// Oracle: the table above, written by hand from the leaf's rules.
/// Bite: derive `runner.mode = headless` into every cell (the row with no runner value gets a
/// mode), drop the capability refusal, or drop `runner.mode` from the known paths.
#[tokio::test]
async fn session_resolve_table() {
    for path in [paths::RUNNER_MODE, paths::RUNNER_IDLE_S] {
        assert!(
            candler_core::resolve::layers::is_known_path(&fp(path)),
            "{path} is a known path"
        );
    }
    let table = rows();
    assert!(table.len() >= 10, "the table is not empty");
    for row in table {
        let outcome = resolve(&row.file, row.capable).await;
        match (&row.expect, outcome) {
            (Ok((mode, idle)), Ok(resolution)) => {
                assert_eq!(
                    held(&resolution, paths::RUNNER_MODE).map(|(value, _)| value),
                    *mode,
                    "{}: runner.mode",
                    row.name
                );
                assert_eq!(
                    held(&resolution, paths::RUNNER_IDLE_S),
                    *idle,
                    "{}: idle",
                    row.name
                );
            }
            (Err(check), Err(ResolveError::Session(refusal))) => {
                assert_eq!(refusal.check(), *check, "{}: failed check", row.name);
                assert_eq!(
                    Refusal::code(&refusal).as_str(),
                    "experiment.session_refused",
                    "{}: the author's code",
                    row.name
                );
                assert_eq!(Refusal::side(&refusal), Side::Experiment);
            }
            (expected, got) => panic!("{}: expected {expected:?}, got {:?}", row.name, got.is_ok()),
        }
    }
}

/// The experiment text with the factors `factors` (already TOML) and no `[fixed]` value.
fn experiment_with(factors: &str) -> ExperimentFile {
    let text = format!(
        "schema = \"experiment/1\"\nreplicates = 1\n\n{factors}\n[budget.per_run]\nwall_s = 60\n\n\
         [harness]\nname = \"claude-code\"\n"
    );
    ExperimentFile::from_toml_str(&text).expect("an experiment")
}

/// Plans `file` over the resolution of `fixed`, on a driver that is, or is not, capable, and
/// returns the cells' values and, per cell, the sources a job would record.
async fn planned(
    file: &ExperimentFile,
    fixed: &[(&str, Value)],
    capable: bool,
) -> Result<Vec<(Vec<(String, Value)>, Vec<(String, bool)>)>, PlanError> {
    let mut all = vec![(
        "harness",
        json!({"name": "claude-code", "version": "2.1.311"}),
    )];
    all.extend(fixed.iter().map(|(path, value)| (*path, value.clone())));
    let resolution = resolve(&all, true).await.expect("the fixed values resolve");
    let (dir, store, lock) = support::run_plan::fresh_store();
    let ctx = PlanCtx {
        store,
        experiment_lock: lock,
        secrets_present: BTreeSet::new(),
        input_targets: Vec::new(),
        driver: Some(if capable {
            Arc::new(ClaudeCodeDriver::new())
        } else {
            Arc::new(OpenCodeDriver::new())
        }),
    };
    let outcome = plan_runs(&ctx, file, &resolution, Force::No, PlanMode::Check)?;
    let spec = JobSpec {
        experiment: file.clone(),
        resolutions: vec![candler_core::runner::references::Resolved {
            tuple: Vec::new(),
            resolution,
        }],
        plans: outcome.plans.clone(),
        budget: file.budget().clone(),
        force: false,
        inputs: Vec::new(),
        evaluation_inputs: Vec::new(),
    };
    let cells = cells_of(&spec, &outcome, &BTreeSet::new(), &BTreeMap::new());
    drop(dir);
    Ok(cells
        .values()
        .map(|cell| {
            let values = cell
                .comparable
                .values()
                .iter()
                .filter_map(|value| {
                    Some((value.path().to_string(), value.value()?.as_value().clone()))
                })
                .collect();
            let sources = cell
                .sources
                .iter()
                .map(|entry| {
                    (
                        entry.path().to_string(),
                        matches!(entry.source(), ValueSource::Derived { .. }),
                    )
                })
                .collect();
            (values, sources)
        })
        .collect())
}

fn value_of(values: &[(String, Value)], path: &str) -> Option<Value> {
    values
        .iter()
        .find(|(own, _)| own == path)
        .map(|(_, value)| value.clone())
}

/// Guards: M4 D1, I12 — the session rule is settled per cell: a session cell whose mode is a
/// factor level is the same cell as its `[fixed]` twin (the same values, `runner.idle_s = 60`
/// derived in both), a bad factor-level mode and a factor-level session on a driver that cannot
/// run one are refused when planning with the author's code `experiment.session_refused`, never
/// when running, and `runner.idle_s` in `[fixed]` with factor modes `headless` and `session` is
/// refused as a whole, at resolve, because it applies to session cells only.
/// Oracle: the experiment texts below; the twin's values are the `[fixed]` cell's own.
/// Bite: leave the factor-level cells out of the session rule (no idle derived, no refusal).
#[tokio::test]
async fn session_resolve_settles_each_cell() {
    let twin_fixed = planned(
        &experiment_with(""),
        &[(paths::RUNNER_MODE, json!("session"))],
        true,
    )
    .await
    .expect("plans");
    let twin_factor = planned(
        &experiment_with("[[factors]]\npath = \"runner.mode\"\nlevels = [\"session\"]\n"),
        &[],
        true,
    )
    .await
    .expect("plans");
    assert_eq!(twin_fixed.len(), 1);
    assert_eq!(
        twin_factor, twin_fixed,
        "the factor level is its fixed twin, values and sources"
    );
    let (values, sources) = twin_fixed.first().expect("a cell");
    assert_eq!(value_of(values, paths::RUNNER_IDLE_S), Some(json!(60)));
    assert!(
        sources.contains(&(paths::RUNNER_IDLE_S.to_owned(), true)),
        "the default is derived: {sources:?}"
    );
    let table_level = planned(
        &experiment_with("[[factors]]\npath = \"runner\"\nlevels = [{ mode = \"session\" }]\n"),
        &[],
        true,
    )
    .await
    .expect("plans");
    assert_eq!(
        table_level, twin_fixed,
        "a table-valued level is the same cell and labels the idle the same"
    );
    let both = planned(
        &experiment_with(
            "[[factors]]\npath = \"runner.mode\"\nlevels = [\"headless\", \"session\"]\n",
        ),
        &[],
        true,
    )
    .await
    .expect("plans");
    let mut idles: Vec<Option<Value>> = both
        .iter()
        .map(|(values, _)| value_of(values, paths::RUNNER_IDLE_S))
        .collect();
    idles.sort_by_key(Option::is_some);
    assert_eq!(
        idles,
        [None, Some(json!(60))],
        "only the session cell holds an idle"
    );
    let factor_modes = |levels: &str| {
        experiment_with(&format!(
            "[[factors]]\npath = \"runner.mode\"\nlevels = {levels}\n"
        ))
    };
    for (name, levels, capable, check) in [
        (
            "a bad mode",
            "[\"headless\", \"sesion\"]",
            true,
            "mode_valid@1",
        ),
        (
            "no capability",
            "[\"headless\", \"session\"]",
            false,
            "session_capable@1",
        ),
    ] {
        match planned(&factor_modes(levels), &[], capable).await {
            Err(PlanError::Session(refusal)) => {
                assert_eq!(refusal.check(), check, "{name}");
                assert_eq!(
                    Refusal::code(&refusal).as_str(),
                    "experiment.session_refused"
                );
            }
            other => panic!(
                "{name}: expected a session refusal, got {:?}",
                other.map(|cells| cells.len())
            ),
        }
    }
    match resolve(&[(paths::RUNNER_IDLE_S, json!(5))], true).await {
        Err(ResolveError::Session(refusal)) => {
            assert_eq!(refusal.check(), "idle_s_needs_session@1");
        }
        other => panic!("idle in [fixed] without a mode: {:?}", other.is_ok()),
    }
}

/// Guards: R01 §Harness drivers — a setting the driver cannot honour is refused when the cells are
/// planned, before any job exists, with the driver's own code: an `OpenCode` cell with a turn cap
/// answers `experiment.setting_unsupported` (experiment side), and the same cell without the cap
/// plans.
/// Oracle: the refused `budget.per_run.turns` row of `OpenCode`'s settings table, which the
/// `oc_step_cap` fixture backs.
/// Bite: drop the settings pass from the plan (the capped cell plans, and fails only when its run
/// is prepared).
#[tokio::test]
async fn session_plan_refuses_a_setting_the_driver_cannot_honour() {
    let file = experiment_with("");
    let mode = ("permission_mode", json!("bypassPermissions"));
    assert!(
        planned(&file, std::slice::from_ref(&mode), false)
            .await
            .is_ok(),
        "the cell without a cap plans"
    );
    match planned(&file, &[mode, ("budget.per_run.turns", json!(5))], false).await {
        Err(error) => {
            assert_eq!(
                Refusal::code(&error).as_str(),
                "experiment.setting_unsupported"
            );
            assert_eq!(Refusal::side(&error), Side::Experiment);
        }
        Ok(_) => panic!("an OpenCode cell with a turn cap planned"),
    }
}

/// Guards: an effort or a permission mode that names nothing is refused once, when the cells are
/// planned, as `experiment.cell_value_invalid` at the field, whichever driver the cell meets, and
/// the same cell with a level and a mode that exist plans.
/// Oracle: the field pointers written by hand; the values go through the real resolve step and
/// `plan_runs`.
/// Bite: let the plan pass an unnamed text on to a driver (Claude Code would write it to its
/// command line; `OpenCode` would answer `setting_unsupported`).
#[tokio::test]
async fn an_unnamed_effort_or_mode_is_refused_at_its_field_for_each_driver() {
    let file = experiment_with("");
    let mode = ("permission_mode", json!("bypassPermissions"));
    for capable in [true, false] {
        for (path, pointer) in [
            ("model.effort", "/model/effort"),
            ("permission_mode", "/permission_mode"),
        ] {
            let fixed: Vec<(&str, Value)> = if path == "permission_mode" {
                vec![(path, json!("turbo"))]
            } else {
                vec![mode.clone(), (path, json!("turbo"))]
            };
            match planned(&file, &fixed, capable).await {
                Err(error) => {
                    assert_eq!(
                        Refusal::code(&error).as_str(),
                        "experiment.cell_value_invalid",
                        "{path}, capable {capable}"
                    );
                    assert_eq!(
                        Refusal::path(&error).as_deref(),
                        Some(pointer),
                        "{path}, capable {capable}"
                    );
                }
                Ok(_) => panic!("{path}, capable {capable}: an unnamed text planned"),
            }
        }
    }
}

/// Guards: every permission-mode spelling Claude Code reads plans on Claude Code and reaches
/// `--permission-mode` as Claude Code's own word, `manual` as `default`; `OpenCode` refuses `auto`
/// and `dontAsk` as `experiment.setting_unsupported`, and so does an explicit `default`, with
/// `OpenCode`'s reason; a cell without a mode asks the driver nothing, so both drivers plan it.
/// Oracle: the modes of the Claude Code CLI reference (`--permission-mode`), written by hand.
/// Bite: drop `Auto` or `DontAsk` from `PermissionMode`, or the `manual` alias, or ask the driver
/// about `default` for an absent mode.
#[tokio::test]
async fn every_claude_code_permission_mode_plans_and_opencode_refuses_what_it_cannot_carry() {
    let file = experiment_with("");
    let driver = ClaudeCodeDriver::new();
    let workspace = Workspace::new(Path::new("/work/run"));
    for (text, word) in [
        ("default", "default"),
        ("manual", "default"),
        ("acceptEdits", "acceptEdits"),
        ("plan", "plan"),
        ("bypassPermissions", "bypassPermissions"),
        ("auto", "auto"),
        ("dontAsk", "dontAsk"),
    ] {
        assert!(
            planned(&file, &[("permission_mode", json!(text))], true)
                .await
                .is_ok(),
            "{text} on Claude Code"
        );
        let toml = format!(
            "schema = \"experiment/1\"\nreplicates = 1\n\n[fixed]\npermission_mode = \"{text}\"\n\
             \"prompt.template\" = \"go\"\n\"model.id\" = \"m\"\n\n[budget.per_run]\nwall_s = 60\n\n\
             [harness]\nname = \"claude-code\"\n"
        );
        let experiment = ExperimentFile::from_toml_str(&toml).expect("an experiment");
        let cells = experiment.cells();
        let values = cells.first().expect("one cell");
        let plan = driver
            .plan(&Cell::new(&values.values), &workspace)
            .expect("a plan");
        assert_eq!(
            after(plan.command.argv(), "--permission-mode"),
            Some(word),
            "{text}"
        );
    }
    for text in ["auto", "dontAsk"] {
        match planned(&file, &[("permission_mode", json!(text))], false).await {
            Err(error) => assert_eq!(
                Refusal::code(&error).as_str(),
                "experiment.setting_unsupported",
                "{text}"
            ),
            Ok(_) => panic!("an OpenCode cell in {text} mode planned"),
        }
    }
    assert!(
        planned(&file, &[], true).await.is_ok(),
        "a Claude Code cell without a mode"
    );
    assert!(
        planned(&file, &[], false).await.is_ok(),
        "an OpenCode cell without a mode"
    );
    match planned(&file, &[("permission_mode", json!("default"))], false).await {
        Err(error) => {
            assert_eq!(
                Refusal::code(&error).as_str(),
                "experiment.setting_unsupported"
            );
            assert!(
                error.to_string().contains("Claude Code's default mode"),
                "OpenCode's reason for `default`: {error}"
            );
        }
        Ok(_) => panic!("an OpenCode cell in default mode planned"),
    }
}

// ---------------------------------------------------------------------------------------------
// P1: a model factor of tables.
// ---------------------------------------------------------------------------------------------

/// The argument after `flag` in `argv`.
fn after<'a>(argv: &'a [String], flag: &str) -> Option<&'a str> {
    let at = argv.iter().position(|word| word == flag)?;
    argv.get(at + 1).map(String::as_str)
}

/// Guards: M4 D6 — a model factor whose levels are tables gives each cell its own flags in the
/// driver's argv, in a headless command and in a session command alike: `--model` and
/// `--effort` follow the level's `id` and `effort`, and a level without `effort` has no
/// `--effort` flag.
/// Oracle: the levels written below; the expected flags are the same words by hand.
/// Bite: flatten the table (every cell takes the first level's values), or drop `model.effort`.
#[test]
fn session_profiles_table_levels_reach_each_cells_argv() {
    let text = "schema = \"experiment/1\"\nreplicates = 1\n\n[fixed]\npermission_mode = \"bypassPermissions\"\n\
                \"prompt.template\" = \"go\"\n\n[[factors]]\npath = \"model\"\nlevels = [\n\
                { id = \"fast\", effort = \"low\" },\n{ id = \"deep\", effort = \"max\" },\n{ id = \"plain\" },\n]\n\n\
                [budget.per_run]\nwall_s = 60\n\n[harness]\nname = \"claude-code\"\n";
    let file = ExperimentFile::from_toml_str(text).expect("an experiment");
    let cells = file.cells();
    assert_eq!(cells.len(), 3, "one cell per level");
    let driver = ClaudeCodeDriver::new();
    let workspace = Workspace::new(Path::new("/work/run"));
    let expected = [
        ("fast", Some("low")),
        ("deep", Some("max")),
        ("plain", None),
    ];
    for (values, (model, effort)) in cells.iter().zip(expected) {
        let cell = Cell::new(&values.values);
        let plan = driver.plan(&cell, &workspace).expect("a plan");
        let headless = plan.command;
        let session = plan.session.expect("a session spec");
        for (kind, argv) in [
            ("headless", headless.argv()),
            ("session", session.command.argv()),
        ] {
            assert_eq!(
                after(argv, "--model"),
                Some(model),
                "{kind} {model}: --model"
            );
            assert_eq!(after(argv, "--effort"), effort, "{kind} {model}: --effort");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The input flag of a session's container.
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// S1: when the input closes.
// ---------------------------------------------------------------------------------------------

use std::time::Duration;

use candler_core::runner::exec::session::{CloseRule, Idle};
use candler_harness::spec::{SessionRecord, SessionTracker};

/// One record of a replay.
#[derive(Clone)]
enum Rec {
    Stream(String),
    Hook(String),
}

/// A time of `ms` milliseconds.
fn ms(value: f64) -> Duration {
    Duration::from_secs_f64(value / 1000.0)
}

/// Whether two times are the same to the microsecond.
fn same(left: Duration, right: Duration) -> bool {
    left.abs_diff(right) < Duration::from_micros(1)
}

/// The records of the recorded session `session` with the host times `timings.toml` gives them:
/// each stdout line at its `t_ms`, each hook line at its `seen_ms`, in time order.
fn recorded(session: &str, with_hooks: bool) -> Vec<(Duration, Rec)> {
    let dir = rig::sessions_dir().join(session);
    let timings: toml::Table = std::fs::read_to_string(dir.join("timings.toml"))
        .expect("timings")
        .parse()
        .expect("timings TOML");
    let lines = rig::fixture_lines(session, "stdout.jsonl");
    let hooks = rig::fixture_lines(session, "hooks.jsonl");
    let float = |entry: &toml::Value, key: &str| entry[key].as_float().expect("a time");
    let mut events: Vec<(Duration, Rec)> = Vec::new();
    for entry in timings["stdout"].as_array().expect("stdout timings") {
        let number = usize::try_from(entry["line"].as_integer().expect("a line")).expect("a line");
        events.push((
            ms(float(entry, "t_ms")),
            Rec::Stream(lines[number - 1].clone()),
        ));
    }
    if with_hooks {
        for (entry, line) in timings["hook"]
            .as_array()
            .expect("hook timings")
            .iter()
            .zip(&hooks)
        {
            events.push((ms(float(entry, "seen_ms")), Rec::Hook(line.clone())));
        }
    }
    events.sort_by_key(|(at, _)| *at);
    events
}

/// The state of a replay after its last record: the rule's due time and whether the tracker was
/// quiet at every moment the rule was due.
struct Replayed {
    due: Option<Duration>,
    quiet_when_due: bool,
}

/// Feeds `events` to the Claude Code tracker and a rule, as the runner does.
fn replay(events: &[(Duration, Rec)], idle: Idle) -> Replayed {
    let mut tracker = candler_harness_claude_code::session::Tracker::default();
    let mut rule = CloseRule::new(idle);
    let mut quiet_when_due = true;
    for (at, record) in events {
        // EXPLICIT: an unreadable record leaves the tracker's state unknown, which the rule reads
        let _ = match record {
            Rec::Stream(line) => tracker.feed(SessionRecord::Stream(line.as_bytes())),
            Rec::Hook(line) => tracker.feed(SessionRecord::Hook(line.as_bytes())),
        };
        let state = tracker.state();
        rule.observe(*at, &state);
        if rule.due_at().is_some() {
            quiet_when_due &= state.turn_ended && state.known && state.pending.is_empty();
        }
    }
    Replayed {
        due: rule.due_at(),
        quiet_when_due,
    }
}

/// The stub's script for c2's single turn, then end of input, then exit 0.
fn c2_script(after_result: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let mut steps = rig::replay_of("c2", &BTreeMap::new());
    steps.extend(after_result);
    steps.push(rig::wait_eof(None));
    steps.push(rig::exit(0));
    steps
}

/// Guards: R01 §Session runner, M4 D2 — over the close rule: the input closes `idle_s` after the
/// turn's end of the recorded sessions c2 and c1 (not while c1's task is pending, and after its
/// second turn), never with `idle_s = none`, and not later for a stray frame after the turn's
/// end. The session never closes while a model turn is unsettled (a repeated `Stop` line settles
/// nothing new; a `Stop` is tied to its turn by order and `prompt_id`), and closes once every
/// model turn is settled (a `result` that counts no turn, `num_turns` 0, is one of several
/// coalesced task notifications and needs no `Stop`).
/// Oracle: `timings.toml` of the recorded sessions, by hand: c2's `result` at 1062.01 ms, c1's
/// first `result` at 430.86 ms with one task listed by its `Stop` line, c1's second at 20532.47 ms;
/// the synthetic records below.
/// Bite: count the idle from the last record instead of the turn's end (the stray-frame row), close
/// with a task pending (c1's first row), count the `Stop` lines instead of tying each to its turn
/// (the repeated line settles the second turn), or count every `result` as a turn (the coalesced
/// shape never closes).
#[test]
fn session_close_follows_the_turns() {
    type Events = Vec<(Duration, Rec)>;
    let stream = |text: &str| Rec::Stream(text.to_owned()); // BORROW: the row owns its records
    let stop = |id: &str| {
        Rec::Hook(format!(
            r#"{{"written_ns":1,"payload":{{"prompt_id":"{id}","hook_event_name":"Stop","last_assistant_message":"hi","background_tasks":[],"session_crons":[]}}}}"#
        ))
    };
    let assistant = || stream(r#"{"type":"assistant","message":{"content":[]}}"#);
    let result = |turns: u64| {
        stream(&format!(
            r#"{{"type":"result","subtype":"success","is_error":false,"num_turns":{turns},"result":"hi"}}"#
        ))
    };
    let notification = || stream(r#"{"type":"system","subtype":"task_notification"}"#);
    let mut c1_first = recorded("c1", true);
    let first_result_at = recorded("c1", false)[7].0;
    c1_first.retain(|(at, _)| *at <= first_result_at);
    let mut stray = recorded("c2", true);
    stray.push((
        ms(1662.01),
        stream(r#"{"type":"system","subtype":"task_updated","session_id":"s"}"#),
    ));
    stray.sort_by_key(|(at, _)| *at);
    let rows: Vec<(&str, Events, Idle, Option<f64>)> = vec![
        (
            "c2: due idle_s after the turn's end",
            recorded("c2", true),
            Idle::Seconds(2),
            Some(1062.01 + 2000.0),
        ),
        (
            "c1 after its first result: a task is pending",
            c1_first,
            Idle::Seconds(1),
            None,
        ),
        (
            "c1 whole: due after the second result",
            recorded("c1", true),
            Idle::Seconds(3),
            Some(20532.47 + 3000.0),
        ),
        (
            "idle_s none: never",
            recorded("c2", true),
            Idle::Never,
            None,
        ),
        (
            "a stray frame 600 ms after the turn's end does not move the close",
            stray,
            Idle::Seconds(2),
            Some(1062.01 + 2000.0),
        ),
        (
            "the same Stop line twice, then a second result with no Stop line of its own: unknown",
            vec![
                (ms(0.0), assistant()),
                (ms(10.0), result(1)),
                (ms(21.0), stop("p1")),
                (ms(40.0), stop("p1")),
                (ms(2000.0), assistant()),
                (ms(2100.0), result(1)),
            ],
            Idle::Seconds(1),
            None,
        ),
        (
            "coalesced notifications: results that count no turn need no Stop line",
            vec![
                (ms(0.0), assistant()),
                (ms(10.0), result(1)),
                (ms(21.0), stop("p1")),
                (ms(500.0), notification()),
                (ms(510.0), result(0)),
                (ms(520.0), notification()),
                (ms(530.0), result(0)),
                (ms(540.0), assistant()),
                (ms(550.0), result(1)),
                (ms(561.0), stop("p2")),
            ],
            Idle::Seconds(1),
            Some(561.0 + 1000.0),
        ),
    ];
    for (name, events, idle, due_ms) in rows {
        let replayed = replay(&events, idle);
        match due_ms {
            None => assert_eq!(replayed.due, None, "{name}"),
            Some(expected) => {
                let due = replayed
                    .due
                    .unwrap_or_else(|| panic!("{name}: no due time"));
                assert!(
                    same(due, ms(expected)),
                    "{name}: due at {due:?}, expected {expected} ms"
                );
            }
        }
        assert!(replayed.quiet_when_due, "{name}: quiet whenever due");
    }
}

/// The stub's script for c1: the first turn leaves a background task pending, the stub waits up to
/// half a second for the input to close (it must not) while the task runs, and the notification
/// starts a second turn; then end of input, then exit 0. The wait comes before the notification's
/// first line (line 9).
fn c1_script() -> Vec<Value> {
    let mut between = BTreeMap::new();
    between.insert(9, vec![rig::wait_eof(Some(0.5))]);
    let mut steps = rig::replay_of("c1", &between);
    steps.push(rig::wait_eof(None));
    steps.push(rig::exit(0));
    steps
}

/// The turn ends and the close the stub saw, in the order it saw them: `result` for a turn's end,
/// `eof` for the end of its input.
fn heard(ran: &rig::Ran) -> Vec<&str> {
    ran.trace
        .iter()
        .filter_map(|(_, kind, detail)| match (kind.as_str(), detail.as_str()) {
            ("out", "result") => Some("result"),
            ("eof", _) => Some("eof"),
            _ => None,
        })
        .collect()
}

/// Guards: R01 §Session runner, M4 D2 — through the run loop (a stub harness replaying the
/// recorded sessions over a fake isolation), the harness's stdin closes once, after the last
/// turn's `result` and never before it: not while a background task is pending, and never under
/// `idle_s = none`. When the close falls `idle_s` after the turn's end is the rule's own guard,
/// `session_close_follows_the_turns`.
/// Oracle: the stub's own trace of its output and of its stdin's end, in the order the stub saw
/// them; c1 leaves a task pending after its first result and the stub holds the second turn back
/// until the input closes or half a second has passed.
/// Bite: close at the first turn's end whatever is pending (the c1 row hears `eof` between the
/// results) or close under `none` (the third row hears `eof`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_close_wired_through_the_run_loop() {
    let closing = rig::cell_values(&[("runner.idle_s", j!(0))]);
    let never = rig::cell_values(&[
        ("runner.idle_s", j!("none")),
        ("budget.per_run.wall_s", j!(1)),
    ]);
    let rows = [
        (
            "one turn, nothing pending",
            c2_script(Vec::new()),
            &closing,
            j!({"kind": "completed"}),
            vec!["result", "eof"],
        ),
        (
            "a task pending after the first turn",
            c1_script(),
            &closing,
            j!({"kind": "completed"}),
            vec!["result", "result", "eof"],
        ),
        (
            "idle_s none",
            c2_script(Vec::new()),
            &never,
            j!({"kind": "cap", "cap": "wall"}),
            vec!["result"],
        ),
    ];
    for (name, steps, values, ended_by, order) in rows {
        let ran = rig::run(&steps, values, Graced::session(true), None).await;
        let _ = ran.outcome();
        assert_eq!(heard(&ran), order, "{name}: what the stub heard, in order");
        assert_eq!(ran.measured("run.ended_by"), Some(ended_by), "{name}");
    }
}

// ---------------------------------------------------------------------------------------------
// S2: what a session records.
// ---------------------------------------------------------------------------------------------

use candler_core::jobs::model::JobCause;
use serde_json::json as j;

/// The tool names of the init line of the recorded session `session`, sorted and deduplicated.
fn init_tools(session: &str) -> Value {
    let line = rig::fixture_lines(session, "stdout.jsonl")
        .into_iter()
        .find(|line| line.contains("\"subtype\":\"init\""))
        .expect("an init line");
    let value: Value = serde_json::from_str(&line).expect("init JSON");
    let mut names: Vec<String> = value["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool.as_str().expect("a name").to_owned())
        .collect();
    names.sort();
    names.dedup();
    Value::from(names)
}

/// The turns of c2 as the stub plays them, then the stub waits for the end of its input: one turn
/// for each flag of `with_stop`, each a result that counts two turns, and the Stop line of the turn
/// when its flag is set.
fn turns_script(with_stop: &[bool]) -> Vec<Value> {
    let lines = rig::fixture_lines("c2", "stdout.jsonl");
    let stop_line = rig::fixture_lines("c2", "hooks.jsonl")
        .into_iter()
        .find(|line| line.contains("\"hook_event_name\":\"Stop\""))
        .expect("a Stop line");
    let mut script = Vec::new();
    for (turn, stop) in with_stop.iter().enumerate() {
        for line in &lines {
            let line = line.replace("\"num_turns\":1", "\"num_turns\":2");
            if *stop && line.contains("\"type\":\"result\"") {
                script.push(rig::hook(&stop_line.replace(
                    "746d51f1-9ffb-45ce-8416-088580bcf6de",
                    &format!("turn-{turn}"),
                )));
            }
            script.push(rig::out_of(&line));
        }
    }
    script.push(rig::wait_eof(None));
    script
}

/// The values of a session cell that only a cap or a job stop ends: no idle close, and a wall of
/// `wall_s` seconds.
fn held_open(wall_s: u64, extra: &[(&str, Value)]) -> Vec<(String, Value)> {
    let mut values = vec![
        ("runner.idle_s", j!("none")),
        ("budget.per_run.wall_s", j!(wall_s)),
    ];
    values.extend(extra.iter().cloned());
    rig::cell_values(&values)
}

/// What a row of the measures expects of the manifest.
struct Expect {
    ended_by: Value,
    end: Option<&'static str>,
    forced: bool,
    valid: bool,
}

/// Runs one session over `steps` with the recorded session `session` as its init, and checks what
/// the manifest holds of how it ended: `run.ended_by`, whether the run is valid, `session.end`,
/// `session.close_forced` and the seal; and, unless a stop on the stub's trace ended it, a turn counted
/// and the census of init tools.
async fn ended(
    session: &str,
    steps: &[Value],
    values: &[(String, Value)],
    driver: Graced<ClaudeCodeDriver>,
    cancel: Option<(JobCause, &str)>,
    expect: Expect,
) -> rig::Ran {
    let cancel_marker = cancel.as_ref().map(|(_, marker)| *marker);
    let ran = rig::run(steps, values, driver, cancel).await;
    let outcome = ran.outcome();
    assert_eq!(
        ran.measured("run.ended_by"),
        Some(expect.ended_by),
        "run.ended_by ({:?})",
        outcome.invalid
    );
    assert_eq!(
        outcome.invalid.is_none(),
        expect.valid,
        "the run is valid: {:?}",
        outcome.invalid
    );
    assert_eq!(
        ran.measured("session.end"),
        expect.end.map(Value::from),
        "session.end"
    );
    assert_eq!(
        ran.measured("session.close_forced"),
        Some(Value::Bool(expect.forced)),
        "session.close_forced"
    );
    assert!(ran.run_dir.join("run.done").is_file(), "the run is sealed");
    // A stop that comes on the stub's trace says what the stub wrote, not what the core read.
    if cancel_marker.is_none() {
        assert!(
            ran.measured("session.turns")
                .and_then(|turns| turns.as_u64())
                .is_some_and(|turns| turns >= 1),
            "session.turns"
        );
        assert_eq!(
            ran.measured("census.init_tools"),
            Some(init_tools(session)),
            "census.init_tools"
        );
    }
    ran
}

/// The expectation of a session that ends by `ended_by` and records `end`, valid or not.
fn expecting(ended_by: Value, end: Option<&'static str>, valid: bool) -> Expect {
    Expect {
        ended_by,
        end,
        forced: false,
        valid,
    }
}

/// Guards: R01 §Session runner, M4 D3 — a session that the close ends records `session.end =
/// closed` and `run.ended_by = completed`, with `session.turns`, `session.pending_at_end`,
/// `session.idle_s` and `session.yielded_at_ms`, which is not before the stub wrote the turn's
/// result.
/// Oracle: the script, by hand: one turn of c2, `idle_s` 0; the stub's trace of when it opened and
/// when it wrote its result, on one monotonic clock.
/// Bite: record a closed session as a cap.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_ends_closed_after_its_turn() {
    let values = rig::cell_values(&[("runner.idle_s", j!(0))]);
    let ran = ended(
        "c2",
        &c2_script(Vec::new()),
        &values,
        Graced::session(true),
        None,
        expecting(j!({"kind": "completed"}), Some("closed"), true),
    )
    .await;
    assert_eq!(ran.measured("session.turns"), Some(j!(1)));
    assert_eq!(ran.measured("session.pending_at_end"), Some(j!([])));
    assert_eq!(ran.measured("session.idle_s"), Some(j!(0)));
    let floor = (ran.at("out", "result").expect("a result")
        - ran.at("opened", "").expect("opened"))
        * 1000.0;
    let yielded = ran
        .measured("session.yielded_at_ms")
        .and_then(|ms| ms.as_f64())
        .expect("yielded_at_ms");
    assert!(
        yielded >= floor,
        "yielded at {yielded} ms, the stub's result {floor} ms after it opened"
    );
}

/// Guards: R01 §Session runner, M4 D3 — in session mode every `run.*` value is the session's
/// total: usage and turns summed over the results, the cost the harness's cumulative value; a
/// session closed after a background task's turn ends closed.
/// Oracle: the recorded session c1 by hand: results with usage 200+40 and 100+20 tokens, turns 2
/// and 1, total cost 0.0016 then 0.0024.
/// Bite: record the last result's usage as the session's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_totals_span_every_turn_of_c1() {
    let values = rig::cell_values(&[("runner.idle_s", j!(0))]);
    let ran = ended(
        "c1",
        &c1_script(),
        &values,
        Graced::session(true),
        None,
        expecting(j!({"kind": "completed"}), Some("closed"), true),
    )
    .await;
    let usage = ran.measured("run.usage").expect("run.usage");
    assert_eq!(usage["input_tokens"], j!(300), "input tokens summed");
    assert_eq!(usage["output_tokens"], j!(60), "output tokens summed");
    assert_eq!(ran.measured("run.num_turns"), Some(j!(3)));
    let cost = ran
        .measured("run.cost_usd")
        .and_then(|cost| cost.as_f64())
        .expect("a cost");
    assert!(
        (cost - 0.0024).abs() < 1e-9,
        "the cost is the cumulative one: {cost}"
    );
    assert_eq!(ran.measured("session.turns"), Some(j!(2)));
}

/// Guards: R01 §Session runner, M4 D3 — a session whose turns exceed the turn limit across its
/// results ends at the cap: `session.end = cap`, `run.ended_by = cap(turns)`, no more turn than
/// the one that crossed the limit.
/// Oracle: the script, by hand: two results of two turns each against a limit of three, then the
/// stub waits for an input end that only the cap's stop can answer.
/// Bite: ignore the limit (the wall ends the run).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_ends_at_the_turn_limit() {
    let values = held_open(1, &[("budget.per_run.turns", j!(3))]);
    let ran = ended(
        "c2",
        &turns_script(&[true, true]),
        &values,
        Graced::session(true),
        None,
        expecting(j!({"kind": "cap", "cap": "turns"}), Some("cap"), true),
    )
    .await;
    assert_eq!(ran.measured("session.turns"), Some(j!(2)));
    assert_eq!(
        ran.measured("run.num_turns"),
        Some(j!(4)),
        "the run's turns are the sum over the session's results"
    );
}

/// Guards: R01 §Session runner, M4 D3 — a turn limit equal to the turns one result counts is not
/// exceeded: the session goes on and closes.
/// Oracle: the script, by hand: one result of two turns against a limit of two, `idle_s` 0.
/// Bite: count the turn limit with `>=`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_goes_on_when_its_turns_equal_the_limit() {
    let values = rig::cell_values(&[("runner.idle_s", j!(0)), ("budget.per_run.turns", j!(2))]);
    let _ = ended(
        "c2",
        &turns_script(&[true]),
        &values,
        Graced::session(true),
        None,
        expecting(j!({"kind": "completed"}), Some("closed"), true),
    )
    .await;
}

/// Guards: R01 §Session runner, M4 D3 — a session the wall ends records `session.end = cap` and
/// `run.ended_by = cap(wall)`.
/// Oracle: the script, by hand: one turn with its Stop line, then the stub waits for an input end
/// that `idle_s = none` never sends; the wall is one second.
/// Bite: record a wall as a closed session.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_ends_at_the_wall() {
    let _ = ended(
        "c2",
        &turns_script(&[true]),
        &held_open(1, &[]),
        Graced::session(true),
        None,
        expecting(j!({"kind": "cap", "cap": "wall"}), Some("cap"), true),
    )
    .await;
}

/// The session of `stops` turns whose hook channel misses a Stop line, ended by the wall: its end
/// is unknown and its run invalid.
async fn incomplete_with(stops: &[bool]) {
    let _ = ended(
        "c2",
        &turns_script(stops),
        &held_open(1, &[]),
        Graced::session(true),
        None,
        expecting(j!({"kind": "unknown"}), Some("hooks_incomplete"), false),
    )
    .await;
}

/// Guards: R01 §Session runner, M4 D3 — a session whose hook channel never delivers a Stop line
/// is `hooks_incomplete` whatever ended it: its end is unknown and its run invalid.
/// Oracle: the script, by hand: one turn with no Stop line, then the stub waits; the wall ends it.
/// Bite: end such a session as the wall's cap.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_is_incomplete_when_no_stop_line_arrives() {
    incomplete_with(&[false]).await;
}

/// Guards: R01 §Session runner, M4 D3 — a session that loses one Stop line after its state was
/// known once is `hooks_incomplete` as well.
/// Oracle: the script, by hand: two turns, the first with its Stop line and the second without;
/// the wall ends it.
/// Bite: count the lost Stop line as settled.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_is_incomplete_when_a_stop_line_is_lost() {
    incomplete_with(&[true, false]).await;
}

/// Guards: R01 §Session runner, M4 D3 — a harness that leaves before the input closes ends the
/// session as `harness_exit`, the run completed.
/// Oracle: the script, by hand: c2's turn, then the stub exits 0, with an `idle_s` of 60 that
/// never comes.
/// Bite: record the exit as a closed session.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_ends_when_the_harness_leaves_first() {
    let mut steps = rig::replay_of("c2", &BTreeMap::new());
    steps.push(rig::exit(0));
    let _ = ended(
        "c2",
        &steps,
        &rig::cell_values(&[("runner.idle_s", j!(60))]),
        Graced::session(true),
        None,
        expecting(j!({"kind": "completed"}), Some("harness_exit"), true),
    )
    .await;
}

/// Guards: R01 §Session runner, M4 D3 — a harness that outlives its grace after the close is
/// stopped and the session records `session.close_forced`, still a closed session.
/// Oracle: the script, by hand: c2's turn, then the stub waits for the input's end and sleeps on
/// for thirty seconds; the grace is 300 ms.
/// Bite: leave `close_forced` false.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_close_is_forced_on_a_harness_that_outlives_its_grace() {
    let mut steps = rig::replay_of("c2", &BTreeMap::new());
    steps.extend([rig::wait_eof(None), rig::sleep(30.0)]);
    let driver = Graced {
        grace: Some(Duration::from_millis(300)),
        ..Graced::session(true)
    };
    let _ = ended(
        "c2",
        &steps,
        &rig::cell_values(&[("runner.idle_s", j!(0))]),
        driver,
        None,
        Expect {
            ended_by: j!({"kind": "completed"}),
            end: Some("closed"),
            forced: true,
            valid: true,
        },
    )
    .await;
}

/// The session of one turn that the experimenter's stop `cause` ends once the stub has written the
/// turn's result, which is the run's `ended_by` and no end of the session.
async fn stopped_by(cause: JobCause, ended_by: Value) {
    let _ = ended(
        "c2",
        &turns_script(&[true]),
        &held_open(5, &[]),
        Graced::session(true),
        Some((cause, "out result")),
        expecting(ended_by, None, false),
    )
    .await;
}

/// Guards: R01 §Session runner, M4 D3, I20 — a job kill mid-session is the experimenter's end, not
/// the session's: the run is invalid, its `ended_by` is `killed` and no `session.end` is recorded.
/// Oracle: the script, by hand: one turn, then the stub waits for an input end `idle_s = none`
/// never sends; the kill comes once the stub has written the turn's result.
/// Bite: charge the kill to the arm as a session end.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_is_not_ended_by_a_job_kill() {
    stopped_by(JobCause::Killed, j!({"kind": "killed"})).await;
}

/// Guards: R01 §Session runner, M4 D3, I20 — the job's budget stopping the run mid-session is the
/// experimenter's end too: `ended_by` is `budget_stop`, the run invalid, no `session.end`.
/// Oracle: as the kill's, with the budget stop in its place.
/// Bite: charge the budget stop to the arm as a session end.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_is_not_ended_by_the_jobs_budget() {
    stopped_by(JobCause::BudgetStop, j!({"kind": "budget_stop"})).await;
}

// ---------------------------------------------------------------------------------------------
// S3: the observation hooks.
// ---------------------------------------------------------------------------------------------

use std::process::{Command, Stdio};

/// Every hook command of the settings file the driver installs.
fn hook_commands() -> Vec<(String, String)> {
    let values = vec![
        ("model.id", j!("m")),
        ("permission_mode", j!("bypassPermissions")),
        ("prompt.template", j!("go")),
    ];
    let resolved: Vec<candler_schemas::values::ResolvedValue> = values
        .into_iter()
        .map(|(path, value)| candler_schemas::values::ResolvedValue::recorded(fp(path), js(value)))
        .collect();
    let driver = ClaudeCodeDriver::new();
    let plan = driver
        .plan(
            &Cell::new(&resolved),
            &Workspace::new(Path::new("/work/run")),
        )
        .expect("a plan");
    let file = plan
        .prepared
        .files
        .iter()
        .find(|file| file.path.as_str() == ".candler/settings.json")
        .expect("the observers' settings file");
    let settings: serde_json::Value =
        serde_json::from_slice(&file.contents).expect("settings JSON");
    let mut commands = Vec::new();
    for (event, entries) in settings["hooks"].as_object().expect("hooks") {
        for entry in entries.as_array().expect("entries") {
            for hook in entry["hooks"].as_array().expect("hooks") {
                commands.push((
                    event.clone(), // BORROW: the list owns its event names
                    hook["command"].as_str().expect("a command").to_owned(), // BORROW: the list owns its commands
                ));
            }
        }
    }
    commands
}

/// Guards: R01 §Session runner, I9 — a hook the driver installs never decides: whatever its input
/// and wherever its log write goes (a home that does not exist, a home that is a file, a read-only
/// home), it exits 0 and prints nothing on stdout, which is where a harness reads a decision.
/// Oracle: the exit status and stdout of `sh -c <command>` run by the test, with `HOME` and the
/// payload set by hand; the harness reads exit 2 as a block and stdout as a decision.
/// Bite: a hook command that ends in `exit 2`, or one that prints its payload to stdout.
#[test]
fn session_hooks_never_decide_whatever_the_log_does() {
    let commands = hook_commands();
    assert!(commands.len() >= 2, "Stop and SessionEnd are installed");
    let dir = tempfile::tempdir().expect("a directory");
    let file = dir.path().join("a-file");
    std::fs::write(&file, "x").expect("a file");
    let readonly = dir.path().join("readonly");
    std::fs::create_dir_all(readonly.join(".candler")).expect("a directory");
    let mut perms = std::fs::metadata(readonly.join(".candler"))
        .expect("metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o500);
    std::fs::set_permissions(readonly.join(".candler"), perms).expect("a mode");
    let homes: [(&str, std::path::PathBuf); 3] = [
        ("a home that does not exist", dir.path().join("missing")),
        ("a home that is a file", file),
        ("a log directory that cannot be written", readonly),
    ];
    let payloads: [&[u8]; 3] = [
        br#"{"hook_event_name":"Stop","background_tasks":[],"session_crons":[]}"#,
        b"\xff\xfe not json at all",
        b"",
    ];
    for (event, command) in &commands {
        for (home_name, home) in &homes {
            for payload in payloads {
                let mut child = Command::new("sh")
                    .args(["-c", command])
                    .env("HOME", home)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .expect("sh runs");
                std::io::Write::write_all(&mut child.stdin.take().expect("stdin"), payload)
                    .expect("the payload");
                let output = child.wait_with_output().expect("the hook ends");
                assert_eq!(
                    output.status.code(),
                    Some(0),
                    "{event} with {home_name}: the hook exits 0"
                );
                assert!(
                    output.stdout.is_empty(),
                    "{event} with {home_name}: the hook prints nothing on stdout"
                );
                assert!(
                    output.stderr.is_empty(),
                    "{event} with {home_name}: the hook prints nothing on stderr: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
    // the read-only directory is made writable again so the temporary directory can be removed
    let mut perms = std::fs::metadata(dir.path().join("readonly/.candler"))
        .expect("metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o700);
    std::fs::set_permissions(dir.path().join("readonly/.candler"), perms).expect("a mode");
}

/// Guards: R01 §Session runner, I9 — the same stub run with the observation hooks installed and
/// without them calls the same tools, runs the same turns and leaves the same files in the
/// workspace: the hooks are installed in the agent's home, never in the workspace.
/// Oracle: the run without hooks, which has no observer at all; the tool-call count is c1's
/// recorded Bash call.
/// Bite: install the hook settings in the workspace (a `.candler` entry appears), or let the
/// hooked run's measures differ (a hook that alters the stream).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_hooks_leave_the_run_as_it_is() {
    let cell = rig::cell_values(&[
        ("runner.idle_s", j!("none")),
        ("budget.per_run.wall_s", j!(4)),
    ]);
    let hooked_steps = {
        let mut steps = rig::replay_of("c1", &BTreeMap::new());
        steps.push(rig::wait_eof(None));
        steps
    };
    let bare_steps: Vec<serde_json::Value> = hooked_steps
        .iter()
        .filter(|step| step.get("hook").is_none())
        .cloned() // BORROW: the run owns its script
        .collect();
    assert!(
        bare_steps.len() < hooked_steps.len(),
        "the hooked script has hook lines"
    );
    let hooked = rig::run(&hooked_steps, &cell, Graced::session(true), None).await;
    let bare = rig::run(&bare_steps, &cell, Graced::session(false), None).await;
    let _ = (hooked.outcome(), bare.outcome());
    for path in ["run.tool_calls", "session.turns", "run.num_turns"] {
        assert_eq!(
            hooked.measured(path),
            bare.measured(path),
            "{path} with and without hooks"
        );
    }
    assert_eq!(hooked.measured("run.tool_calls"), Some(j!({"Bash": 1})));
    assert_eq!(hooked.measured("session.turns"), Some(j!(2)));
    let (with_files, without_files) = (
        file_list(&hooked.run_dir.join("workspace")),
        file_list(&bare.run_dir.join("workspace")),
    );
    assert_eq!(
        with_files, without_files,
        "the workspace holds the same files"
    );
    assert!(
        with_files.iter().all(|file| !file.contains(".candler")),
        "no hook file in the workspace: {with_files:?}"
    );
    assert!(
        hooked.run_dir.join("home/.candler/settings.json").is_file(),
        "the hooks are installed in the home"
    );
    assert!(
        !bare.run_dir.join("home/.candler/settings.json").exists(),
        "no hook is installed without hooks"
    );
    assert!(
        hooked.run_dir.join("raw/hooks.jsonl.gz").is_file(),
        "the hook log is archived as a raw stream: {:?}",
        file_list(&hooked.run_dir)
    );
}

/// Guards: invariant 7 — a run whose hook log shows instruction files loaded records them as the
/// census value `census.instructions`, through the driver's own reader of the log and the core's
/// collection of it. The log is the recorded one of the Claude Code driver's fixtures.
/// Oracle: the fixture's `InstructionsLoaded` lines, and the paths and scopes written by hand.
/// Bite: skip collecting the log, or record the scope of the workspace file as `user`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_census_names_the_instruction_files_the_hooks_saw() {
    let log = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../candler-harness-claude-code/tests/fixtures/instructions/hooks.jsonl");
    let loaded: Vec<serde_json::Value> = std::fs::read_to_string(log)
        .expect("the recorded hook log")
        .lines()
        .filter(|line| line.contains("\"hook_event_name\":\"InstructionsLoaded\""))
        .flat_map(|line| [rig::hook(line), rig::sleep(0.01)])
        .collect();
    assert_eq!(loaded.len(), 6, "three loaded lines, each then a pause");
    let cell = rig::cell_values(&[
        ("runner.idle_s", j!("none")),
        ("budget.per_run.wall_s", j!(4)),
    ]);
    let mut steps = loaded;
    steps.extend(rig::replay_of("c1", &BTreeMap::new()));
    steps.push(rig::wait_eof(None));
    let ran = rig::run(&steps, &cell, Graced::session(true), None).await;
    let _ = ran.outcome();
    assert_eq!(
        ran.measured("census.instructions"),
        Some(j!([
            {"path": "/home/agent/.claude/CLAUDE.md", "scope": "user"},
            {"path": "CLAUDE.md", "scope": "project"},
        ]))
    );
    assert!(
        ran.run_dir.join("raw/hooks.jsonl.gz").is_file(),
        "the hook log is archived once, as `hooks`"
    );
    assert!(
        std::fs::read_dir(ran.run_dir.join("raw"))
            .expect("the raw streams")
            .all(|entry| !entry
                .expect("a raw stream")
                .file_name()
                .to_string_lossy()
                .starts_with("instructions_loaded")),
        "no second archive of the hook log"
    );
}

/// The census run of the recorded log, with `refusing` steps that make the hook log one the core
/// refuses; the log's valid lines follow, so a read that took the file would show them.
async fn census_of_a_refused_log(refusing: Vec<serde_json::Value>) -> rig::Ran {
    let log = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../candler-harness-claude-code/tests/fixtures/instructions/hooks.jsonl");
    let mut steps: Vec<serde_json::Value> = std::fs::read_to_string(log)
        .expect("the recorded hook log")
        .lines()
        .filter(|line| line.contains("\"hook_event_name\":\"InstructionsLoaded\""))
        .flat_map(|line| [rig::hook(line), rig::sleep(0.01)])
        .collect();
    steps.splice(0..0, refusing);
    steps.extend(rig::replay_of("c1", &BTreeMap::new()));
    steps.push(rig::wait_eof(None));
    let cell = rig::cell_values(&[
        ("runner.idle_s", j!("none")),
        ("budget.per_run.wall_s", j!(4)),
    ]);
    let ran = rig::run(&steps, &cell, Graced::session(true), None).await;
    let _ = ran.outcome();
    ran
}

/// Guards: invariant 7 — a hook log the agent made a link is not read: its target's lines reach
/// neither the archive nor the census.
/// Oracle: the target holds `InstructionsLoaded` lines that a followed link would list.
/// Bite: open the log by following links.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_linked_hook_log_is_not_archived() {
    let target = std::env::temp_dir().join(format!("candler-hook-target-{}", std::process::id()));
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../candler-harness-claude-code/tests/fixtures/instructions/hooks.jsonl"),
        &target,
    )
    .expect("a target");
    let ran = census_of_a_refused_log(vec![rig::link(&target)]).await;
    let _ = std::fs::remove_file(&target);
    assert_eq!(ran.measured("census.instructions"), None);
    assert!(!ran.run_dir.join("raw/hooks.jsonl.gz").exists());
}

/// Guards: invariant 7 — a hook log longer than the limit is not archived and records no census.
/// Oracle: the log holds valid `InstructionsLoaded` lines, then more bytes than the limit.
/// Bite: read the log whatever its length.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_oversized_hook_log_is_not_archived() {
    let ran = census_of_a_refused_log(vec![rig::fill(5 * 1024 * 1024)]).await;
    assert_eq!(ran.measured("census.instructions"), None);
    assert!(!ran.run_dir.join("raw/hooks.jsonl.gz").exists());
}
