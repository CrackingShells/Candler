#![cfg(test)]
//! Guards for planning with references: a reference at a path no harness lays out is refused, and
//! another harness's instruction text stays unused.

use std::path::Path;
use std::sync::Arc;

use candler_core::resolve::layers::Resolution;
use candler_core::resolve::reference::{PinStore, Pinned};
use candler_core::resolve::steps::ground_truth::{GroundTruth, TruthFile};
use candler_core::runner::evidence::Inputs;
use candler_core::runner::exec::{CellRun, stage_cell};
use candler_core::runner::plan::{
    Force, Levels, PlanError, PlanMode, PlanOutcome, check_cells, plan_runs,
};
use candler_core::supervise::{EventSink, Supervisor};
use candler_harness::spec::Cell;
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_schemas::execution::{Comparable, ExperimentFile, ReferencePin};
use candler_schemas::primitives::Digest;
use candler_schemas::refusal::Refusal;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::json;

use crate::guard_reference_pin::{Silent, fp, js};
use crate::support::job_orchestrate::QuietDriver;
use crate::support::job_orchestrate::Rig;
use crate::support::pins::resolve_references;
use crate::support::run_plan::{Facts, experiment, fresh_store, plan_ctx, resolution};

/// A resolution that holds a pin at each of `paths`, as `reference_pin@1` leaves a reference.
fn pinned_at(paths: &[&str]) -> Resolution {
    let mut held = resolution(&Facts::base());
    for path in paths {
        let pin: JsonValue = js(json!({"digest": format!("sha256:{}", "b".repeat(64))}));
        held.values.push(ResolvedValue::recorded(fp(path), pin));
    }
    held
}

/// Guards: R1 — a reference at a path that takes one and that the harness lays out nowhere is
/// refused at planning, with its own code, and not run with the reference ignored.
/// Oracle: the code `config.reference_not_laid_out`, written by hand from the contract.
/// Bite: leave `refuse_unlaid` out of `fresh_cells`, and the plan is accepted.
#[test]
fn a_reference_no_harness_lays_out_is_refused() {
    let file = experiment(&["m"], 1);
    // the quiet harness lays out skills only, so the workspace instruction file has no layout
    let error = check_cells(&file, &pinned_at(&["instructions.workspace"]), &QuietDriver)
        .expect_err("a reference with no layout is refused");
    assert_eq!(
        error.code().to_string(),
        "config.reference_not_laid_out",
        "{error}"
    );
}

/// Guards: R1 — a value at a skill's path that is no reference (a text, a number, a list) is
/// refused, not dropped: no skill is laid out from it, and the author meant one.
/// Oracle: the code `config.reference_not_laid_out` and the path in the message.
/// Bite: skip the non-pin values in `refuse_unlaid`, and each plan is accepted.
#[test]
fn a_value_that_is_no_reference_at_a_skill_path_is_refused() {
    let driver = ClaudeCodeDriver::new();
    let file = experiment(&["m"], 1);
    for value in [json!("a skill"), json!(3), json!(["a", "b"])] {
        let mut held = resolution(&Facts::base());
        held.values.push(ResolvedValue::recorded(
            fp("skills.demo"),
            js(value.clone()),
        ));
        let error = check_cells(&file, &held, &driver).expect_err("a skill is a reference");
        assert_eq!(
            error.code().to_string(),
            "config.reference_not_laid_out",
            "{value}: {error}"
        );
        assert!(error.to_string().contains("skills.demo"), "{error}");
    }
}

/// Guards: R1 — the instruction text of another harness is no mistake: it is unused, as it was
/// before references, so one file can serve two harnesses.
/// Oracle: the plan is accepted for a pin at `instructions.global.opencode` beside claude-code's
/// own text.
/// Bite: refuse every path `layout` answers `None` for, and this plan is refused.
#[test]
fn another_harnesss_instruction_reference_stays_unused() {
    let driver = ClaudeCodeDriver::new();
    let file = experiment(&["m"], 1);
    let mut held = pinned_at(&["instructions.global.opencode"]);
    held.values.push(ResolvedValue::recorded(
        fp("instructions.global.claude-code"),
        js(json!("be brief")),
    ));
    check_cells(&file, &held, &driver).expect("another harness's text is unused, not refused");
}

/// A directory of references: the skill directory `skill`, and the files `a.md` and `b.md`.
fn references_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    std::fs::create_dir_all(dir.path().join("refs/skill")).expect("a directory");
    std::fs::write(dir.path().join("refs/skill/SKILL.md"), "# skill\n").expect("a file");
    std::fs::write(dir.path().join("refs/a.md"), "be brief\n").expect("a file");
    std::fs::write(dir.path().join("refs/b.md"), "be thorough\n").expect("a file");
    dir
}

/// An experiment file whose `[fixed]` holds `fixed` and whose factors are `factors`, over the
/// claude-code harness and the retired `[treatment]` table the file still requires.
fn file_of(fixed: &str, factors: &str) -> ExperimentFile {
    let text = format!(
        "schema = \"experiment/1\"\nreplicates = 1\n{factors}\n[fixed]\n{fixed}\n[budget.per_run]\nwall_s = 3600\n\n[harness]\nname = \"claude-code\"\n"
    );
    ExperimentFile::from_toml_str(&text).expect("an experiment file")
}

fn pin_store() -> Arc<PinStore> {
    // TRAIT_OBJECT: the supervisor reports to no job
    let sink: Arc<dyn EventSink> = Arc::new(Silent);
    Arc::new(PinStore::new(Arc::new(Supervisor::new(sink))))
}

/// Plans `file` over the references in `dir` the way `candler run` does: pin them once, then plan
/// with the pins and the harness's driver.
async fn plan(
    file: &ExperimentFile,
    dir: &Path,
    store: &Arc<PinStore>,
) -> Result<PlanOutcome, PlanError> {
    let (_root, state, lock) = fresh_store();
    let facts = Facts::base();
    let mut ctx = plan_ctx(&state, &lock, &facts);
    // TRAIT_OBJECT: the planner reads the registry's driver
    ctx.driver = Some(Arc::new(ClaudeCodeDriver::new()));
    let held = resolve_references(file, dir, store, &resolution(&facts), None)
        .await
        .expect("the references resolve");
    plan_runs(
        &ctx,
        file,
        Levels::from(held.as_slice()).with_store(store),
        Force::No,
        PlanMode::Check,
    )
}

const SKILL: &str = "\"skills.demo\" = {source = \"refs\", path = \"skill\"}\n";
const TEXTS: &str = "[[factors]]\npath = \"instructions.global.claude-code\"\nlevels = [{source = \"refs\", path = \"a.md\"}, {source = \"refs\", path = \"b.md\"}]\n";
const MODELS: &str = "[[factors]]\npath = \"model.id\"\nlevels = [\"x\", \"y\"]\n";

/// Guards: each distinct reference of a plan is pinned and extracted once, whatever number of
/// cells holds it: a skill every cell holds and two texts that two models cross give four cells,
/// and three extractions.
/// Oracle: the cells' pins looked up in the store: `Arc::ptr_eq` for the skill across the four
/// cells, and three distinct extractions in all.
/// Bite: pin a reference again for each cell, and the extractions are four, not three.
#[tokio::test]
async fn cells_that_share_a_reference_share_one_extraction() {
    let dir = references_dir();
    let file = file_of(SKILL, &format!("{MODELS}{TEXTS}"));
    let store = pin_store();
    let outcome = plan(&file, dir.path(), &store).await.expect("a plan");
    assert_eq!(outcome.fresh.len(), 4, "two models times two texts");
    let held = |cell: &Comparable, path: &str| {
        // the instruction texts of a cell are one table at `instructions.global`
        let (root, key) = path.split_once('#').unwrap_or((path, ""));
        let value = cell
            .values()
            .iter()
            .find(|value| value.path().as_str() == root)
            .and_then(ResolvedValue::value)
            .unwrap_or_else(|| panic!("a cell holds `{path}`"));
        let table = if key.is_empty() {
            value.as_value()
        } else {
            &value.as_value()[key]
        };
        let pin: ReferencePin = serde_json::from_value(table.clone()).expect("a pin");
        store
            .held(&pin)
            .expect("the store holds the pin's extraction")
    };
    let skills: Vec<_> = outcome
        .fresh
        .values()
        .map(|cell| held(cell, "skills.demo"))
        .collect();
    assert!(
        skills
            .windows(2)
            .all(|pair| Arc::ptr_eq(&pair[0], &pair[1])),
        "the skill is extracted once for all cells"
    );
    let mut all: Vec<*const Pinned> = outcome
        .fresh
        .values()
        .flat_map(|cell| {
            [
                Arc::as_ptr(&held(cell, "skills.demo")),
                Arc::as_ptr(&held(cell, "instructions.global#claude-code")),
            ]
        })
        .collect();
    all.sort();
    all.dedup();
    assert_eq!(
        all.len(),
        3,
        "one extraction for the skill and one for each text"
    );
}

/// Guards: two levels of one factor whose references pin to one content are refused, as two
/// treatment levels with one pin are: their cells would be one.
/// Oracle: the same file read through two spellings of its source gives one pin; the plan is
/// refused naming the factor.
/// Bite: leave `refuse_equal_references` out of `fresh_cells`, and the plan is accepted.
#[tokio::test]
async fn two_levels_with_one_pin_are_refused() {
    let dir = references_dir();
    let texts = "[[factors]]\npath = \"instructions.global.claude-code\"\nlevels = [{source = \"refs\", path = \"a.md\"}, {source = \"refs/\", path = \"a.md\"}]\n";
    let file = file_of("", texts);
    let error = plan(&file, dir.path(), &pin_store())
        .await
        .expect_err("two levels with one pin are one cell");
    assert!(
        error
            .to_string()
            .contains("`instructions.global.claude-code` pin to one reference"),
        "{error}"
    );
}

/// Guards: R1 — a directory at a path the layout makes a file, and a file at a path it makes a
/// directory, are refused at planning, each with the layout's code.
/// Oracle: claude-code lays `instructions.global.claude-code` out as a file and `skills.demo` as a
/// directory (its driver rows); the fixture holds the other kind at each.
/// Bite: skip the kind check in `refuse_unlaid`, and both plans are accepted.
#[tokio::test]
async fn a_tree_of_the_other_kind_is_refused() {
    let dir = references_dir();
    for (fixed, path) in [
        (
            "\"instructions.global.claude-code\" = {source = \"refs\", path = \"skill\"}\n",
            "directory",
        ),
        (
            "\"skills.demo\" = {source = \"refs\", path = \"a.md\"}\n",
            "file",
        ),
    ] {
        let file = file_of(fixed, "");
        let error = plan(&file, dir.path(), &pin_store())
            .await
            .expect_err("the other kind is refused");
        assert_eq!(
            error.code().to_string(),
            "config.reference_not_laid_out",
            "{path}: {error}"
        );
    }
}

/// Guards: I8 — a factor-level reference whose file holds the bytes of an evaluator-only input is
/// refused with the ground-truth code before the job is planned, as a fixed one is by
/// `ground_truth@1`; the cells' references are pinned after the resolver and would otherwise
/// reach the agent unscanned.
/// Oracle: the digest of the bytes of `a.md` (`be brief`), written by hand as the truth file's.
/// Bite: leave `ground_truth@1` out of the resolver `candler run` builds, and the level reaches the agent.
#[tokio::test]
async fn a_level_holding_an_evaluator_only_input_is_refused() {
    let dir = references_dir();
    let file = file_of("", TEXTS);
    let store = pin_store();
    let truth = GroundTruth::new(vec![TruthFile {
        kind: "truth".to_owned(),
        path: "gt.txt".to_owned(),
        digest: Digest::of_bytes(b"be brief\n"),
    }]);
    let error = resolve_references(
        &file,
        dir.path(),
        &store,
        &resolution(&Facts::base()),
        Some(truth),
    )
    .await
    .expect_err("the level holds the ground truth");
    assert_eq!(
        error.code().to_string(),
        "isolation.ground_truth_exposed",
        "{error}"
    );
    assert!(error.to_string().contains("gt.txt"), "{error}");
}

/// Guards: two levels of a factor over the whole table `instructions.global` whose references pin
/// to one content are refused, as two levels of a factor at one reference's own path are.
/// Oracle: one file read through two spellings of its source gives one pin; the refusal names the
/// factor.
/// Bite: look only at factors whose own path takes a reference, and the plan is accepted.
#[tokio::test]
async fn two_levels_of_a_whole_table_factor_with_one_pin_are_refused() {
    let dir = references_dir();
    let texts = "[[factors]]\npath = \"instructions.global\"\nlevels = [{claude-code = {source = \"refs\", path = \"a.md\"}}, {claude-code = {source = \"refs/\", path = \"a.md\"}}]\n";
    let file = file_of("", texts);
    let error = plan(&file, dir.path(), &pin_store())
        .await
        .expect_err("two levels with one pin are one cell");
    assert!(
        error
            .to_string()
            .contains("of `instructions.global` pin to one reference"),
        "{error}"
    );
}

/// Guards: gate 5's staging half — each cell of a factor of instruction references is staged
/// with its own reference's bytes at the harness's instruction file in the agent's home, read
/// from the one extraction the plan's store holds.
/// Oracle: the bytes of `a.md` and `b.md`, written by hand in the fixture; claude-code's global
/// instruction file is `.claude/CLAUDE.md` (its driver row).
/// Bite: lay the extraction out nowhere, and no cell has the file.
#[tokio::test]
async fn each_cell_is_staged_with_its_own_instruction_file() {
    let dir = references_dir();
    let file = file_of(
        "\"prompt.template\" = \"say hello\"\n\"model.endpoint\" = \"http://127.0.0.1:9\"\n\"model.id\" = \"m\"\n",
        TEXTS,
    );
    let rig = Rig::new(0);
    let mut rt = rig.runtime();
    rt.driver = Arc::new(ClaudeCodeDriver::new());
    let outcome = plan(&file, dir.path(), &rt.pins).await.expect("a plan");
    let mut staged = Vec::new();
    for comparable in outcome.fresh.values() {
        let cell = CellRun::new(
            comparable.clone(),
            outcome.experiment.clone(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Inputs::default(),
        );
        let (workspace, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        stage_cell(
            &rt,
            &cell,
            comparable,
            &Cell::new(comparable.values()),
            workspace.path(),
            home.path(),
        )
        .await
        .expect("the cell is staged");
        staged.push(
            std::fs::read_to_string(home.path().join(".claude/CLAUDE.md"))
                .expect("the instruction file"),
        );
    }
    staged.sort();
    assert_eq!(staged, ["be brief\n", "be thorough\n"]);
}
