//! Guards for planning with references: a reference at a path no harness lays out is refused, and
//! another harness's instruction text stays unused; and for resuming: a resume finds each stored
//! cell by its own level.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::test_support::manifest::{CellSpec, RunSpec};
use crate::test_support::store_fixtures::seal;
use candler_core::resolve::layers::Resolution;
use candler_core::resolve::reference::{PinStore, Pinned};
use candler_core::runner::evidence::Inputs;
use candler_core::runner::exec::{CellRun, stage_cell};
use candler_core::runner::plan::{
    Force, Levels, PlanCtx, PlanError, PlanMode, PlanOutcome, check_cells, plan_runs,
};
use candler_core::runner::references::Resolved;
use candler_core::store::Store;
use candler_core::supervise::{EventSink, Supervisor};
use candler_harness::spec::Cell;
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_schemas::execution::{Comparable, ExperimentFile, ReferencePin};
use candler_schemas::primitives::Digest;
use candler_schemas::refusal::Refusal;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::json;

use crate::test_support::events::Silent;
use crate::test_support::job_orchestrate::QuietDriver;
use crate::test_support::job_orchestrate::Rig;
use crate::test_support::pins::{fp, js};
use crate::test_support::pins::{ground_truth, resolve_references};
use crate::test_support::run_plan::{Facts, experiment, fresh_store, plan_ctx, resolution};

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

/// An experiment file of one replicate whose `[fixed]` holds `fixed` and whose factors are
/// `factors`, over the claude-code harness.
fn file_of(fixed: &str, factors: &str) -> ExperimentFile {
    file_with(fixed, factors, 1)
}

/// An experiment file of `replicates` runs per cell whose `[fixed]` holds `fixed` and whose factors
/// are `factors`, over the claude-code harness.
fn file_with(fixed: &str, factors: &str, replicates: u32) -> ExperimentFile {
    let text = format!(
        "schema = \"experiment/1\"\nreplicates = {replicates}\n{factors}\n[fixed]\n{fixed}\n[budget.per_run]\nwall_s = 3600\n\n[harness]\nname = \"claude-code\"\n"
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
    let truth = ground_truth(Digest::of_bytes(b"be brief\n"));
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
    let rig = Rig::new();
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

/// A directory of three sources, `s1`, `s2` and `s3`, each holding its own `a.md`.
fn sources_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temp dir");
    for (source, text) in [("s1", "one\n"), ("s2", "two\n"), ("s3", "three\n")] {
        std::fs::create_dir_all(dir.path().join(source)).expect("a directory");
        std::fs::write(dir.path().join(source).join("a.md"), text).expect("a file");
    }
    dir
}

/// The pin of `a.md` read at the commit `commit` (repeated to 40 digits) under `tag`, as a git
/// source gives it; its digest follows the commit.
fn git_pin(tag: Option<&str>, commit: char) -> serde_json::Value {
    let mut pin = json!({
        "path": "a.md",
        "digest": format!("sha256:{}", commit.to_string().repeat(64)),
        "commit": commit.to_string().repeat(40),
    });
    if let Some(tag) = tag {
        pin["tag"] = json!(tag); // INDEX: a JSON object member, set in place
    }
    pin
}

/// The pin of `a.md` with the digest `digest` (repeated to 64 digits) and no git identity, as a
/// source that is no git checkout gives it.
fn plain_pin(digest: char) -> serde_json::Value {
    json!({"path": "a.md", "digest": format!("sha256:{}", digest.to_string().repeat(64))})
}

/// The file that holds `a.md` of each of `sources` at claude-code's instruction path (one source
/// in `[fixed]`, several as a factor's levels), and its resolutions with `pins` in place of the
/// pins the sources resolve to, level by level.
async fn pinned_levels(
    dir: &Path,
    sources: &[&str],
    pins: &[serde_json::Value],
) -> (ExperimentFile, Vec<Resolved>) {
    let tables: Vec<String> = sources
        .iter()
        .map(|source| format!("{{source = \"{source}\", path = \"a.md\"}}"))
        .collect();
    let file = match tables.as_slice() {
        [one] => file_of(
            &format!("\"instructions.global.claude-code\" = {one}\n"),
            "",
        ),
        _ => file_of(
            "",
            &format!(
                "[[factors]]\npath = \"instructions.global.claude-code\"\nlevels = [{}]\n",
                tables.join(", ")
            ),
        ),
    };
    let mut held = resolve_references(&file, dir, &pin_store(), &resolution(&Facts::base()), None)
        .await
        .expect("the references resolve");
    assert_eq!(held.len(), pins.len(), "one resolution for each level");
    for (level, pin) in held.iter_mut().zip(pins) {
        level.resolution.values = std::mem::take(&mut level.resolution.values)
            .into_iter()
            .map(|value| {
                let is_pin = value.value().is_some_and(|json| {
                    serde_json::from_value::<ReferencePin>(json.as_value().clone()).is_ok() // BORROW: .clone() hands the JSON to the deserializer
                });
                if is_pin {
                    ResolvedValue::recorded(value.path().clone(), js(pin.clone())) // BORROW: the resolution owns its path and pin
                } else {
                    value
                }
            })
            .collect();
    }
    (file, held)
}

/// The planning context of `state` and `lock`, with claude-code's driver, as `candler run` plans.
fn reference_ctx(state: &Store, lock: &Path) -> PlanCtx {
    let mut ctx = plan_ctx(state, lock, &Facts::base());
    // TRAIT_OBJECT: the planner reads the registry's driver
    ctx.driver = Some(Arc::new(ClaudeCodeDriver::new()));
    ctx
}

/// Plans `file` over `held` in the store of `ctx`.
fn plan_held(
    ctx: &PlanCtx,
    file: &ExperimentFile,
    held: &[Resolved],
    force: Force,
) -> Result<PlanOutcome, PlanError> {
    plan_runs(ctx, file, Levels::from(held), force, PlanMode::Check)
}

/// The pin a cell holds at claude-code's instruction path.
fn instruction_pin(cell: &Comparable) -> Option<&serde_json::Value> {
    cell.values()
        .iter()
        .find(|value| value.path().as_str() == "instructions.global")
        .and_then(ResolvedValue::value)
        .and_then(|json| json.as_value().get("claude-code"))
}

/// The cell of each of `pins`, as a plan of `file` over `held` in an empty store builds it.
fn cells_of(file: &ExperimentFile, held: &[Resolved], pins: &[serde_json::Value]) -> Vec<String> {
    let (_root, state, lock) = fresh_store();
    let out = plan_held(&reference_ctx(&state, &lock), file, held, Force::No).expect("a plan");
    pins.iter()
        .map(|pin| {
            out.fresh
                .iter()
                .find(|(_, cell)| instruction_pin(cell) == Some(pin))
                .map(|(digest, _)| digest.to_string())
                .expect("a cell holds the pin")
        })
        .collect()
}

/// Writes replicate 1 of every cell `out` plans into `state`, sealed, as a run of its experiment
/// leaves it.
fn store_all(state: &Store, out: &PlanOutcome) {
    for (digest, cell) in &out.fresh {
        let manifest = RunSpec {
            comparable: Some(cell.clone()),     // BORROW: the spec owns its cell
            experiment: out.experiment.clone(), // BORROW: the spec owns its digest
            treatment: out.treatments.get(digest).expect("a record").clone(), // BORROW: the spec owns its treatment
            secrets: vec![("API_KEY".to_owned(), true)],
            ..RunSpec::new(CellSpec::of(&[]))
        }
        .manifest();
        assert_eq!(
            manifest.run().cell(),
            digest,
            "the run carries the planner's cell"
        );
        seal(state, &manifest);
    }
}

/// A store holding replicate 1 of every cell of `a.md` of `sources` under `pins`, and the
/// digest of the experiment they were planned as.
async fn stored(
    dir: &Path,
    sources: &[&str],
    pins: &[serde_json::Value],
) -> (tempfile::TempDir, Store, PathBuf, String) {
    let (root, state, lock) = fresh_store();
    let (file, held) = pinned_levels(dir, sources, pins).await;
    let out = plan_held(&reference_ctx(&state, &lock), &file, &held, Force::No)
        .expect("the stored experiment plans");
    store_all(&state, &out);
    (root, state, lock, out.experiment.to_string())
}

/// What a plan that replays every stored cell gives: no run left, and the cells it sealed.
fn replayed(out: &PlanOutcome) -> (usize, BTreeSet<String>) {
    (
        out.plans.len(),
        out.sealed
            .iter()
            .map(|key| key.cell().to_string())
            .collect(),
    )
}

/// Guards: a resume after a stop runs the remaining replicates, each under the stored cell of its
/// own level, when the levels are image tags the file sets and the resolution derives another
/// image ID at that path: the set image is compared by value,
/// and only a derived image ID is a re-checked fact. A resume of reference levels is the resume
/// row of `a_stored_cell_answers_the_level_of_its_own_reference`.
/// Oracle: the cells of the first plan, whose replicate 1 is sealed: the resume plans replicate 2
/// of each, under that cell as stored.
/// Bite: leave `isolation.image` out of the comparison in `answers`
/// (`runner.stored_cell_answers_many`); compare the stored image with the resolution's in
/// `check_facts` (`runner.fact_changed`, a tag against the derived ID).
#[test]
fn a_resume_runs_each_image_level_under_its_own_stored_cell() {
    let file = file_with(
        "",
        "[[factors]]\npath = \"isolation.image\"\nlevels = [\"arms:b\", \"arms:c\"]\n",
        2,
    );
    let (_root, state, lock) = fresh_store();
    let ctx = reference_ctx(&state, &lock);
    let derived = resolution(&Facts::base());
    let plan = || {
        plan_runs(
            &ctx,
            &file,
            Levels::from(&derived),
            Force::No,
            PlanMode::Check,
        )
    };
    let first = plan().expect("a first plan");
    store_all(&state, &first);
    let again =
        plan().unwrap_or_else(|error| panic!("the resume is refused: {} {error}", error.code()));
    let planned: BTreeMap<String, (u32, Option<Comparable>)> = again
        .plans
        .iter()
        .map(|plan| {
            (
                plan.cell.to_string(),
                (plan.key.replicate(), plan.stored.clone()), // BORROW: the map owns a copy of each stored cell
            )
        })
        .collect();
    let expected: BTreeMap<String, (u32, Option<Comparable>)> = first
        .fresh
        .iter()
        .map(|(digest, cell)| (digest.to_string(), (2, Some(cell.clone())))) // BORROW: the map owns a copy of each first-plan cell
        .collect();
    assert_eq!(
        (planned, again.experiment),
        (expected, first.experiment),
        "each image level runs replicate 2 under its own stored cell"
    );
}

/// Guards: a stored cell answers a fresh cell only when their references agree on path and tag,
/// and on commit when no tag names one; the digest, and the commit a tag names, are re-checked
/// facts. A stored cell that answers a level of its own pin holds that level alone across its
/// experiment. A store another experiment filled is refused by a documented code.
/// Rows: the htn-creator-eval probe (store tags `a` and `b` on one commit, plan `a` and `c`) is
/// refused as `StoredCellUnknown` naming the cell of `b`; a resume of `a` and `b` replays both;
/// one tag on two commits, each level finding its own cell; a stored tag that two fresh levels on
/// two other commits share is `StoredCellAnswersMany`, naming both; the second of two stored
/// levels planned alone leaves the first unanswered; the first commit and a third give the
/// second stored cell the third as a changed fact, which `--force` accepts; untagged levels,
/// where the commit is the identity; and edited content in a source that is no git checkout, a
/// changed fact.
/// Oracle: the rule above, applied by hand to the pins written below; the digests come from plans
/// of the same files in an empty store.
/// Bite: mask the whole pin in `masked`, mask an untagged commit, keep every hit of a stored cell
/// in `match_stored`, or prefer a stored cell's own pin only among its own hits.
#[tokio::test]
async fn a_stored_cell_answers_the_level_of_its_own_reference() {
    let dir = sources_dir();
    let dir = dir.path();
    let (a, b, c) = (
        git_pin(Some("a"), '1'),
        git_pin(Some("b"), '1'),
        git_pin(Some("c"), '2'),
    );

    // The probe: store {a, b}, then plan {a, c}.
    let ab = [a.clone(), b.clone()]; // BORROW: each row owns its pins
    let (_root, state, lock, experiment) = stored(dir, &["s1", "s2"], &ab).await;
    let ctx = reference_ctx(&state, &lock);
    let (file, held) = pinned_levels(dir, &["s1", "s2"], &ab).await;
    let ab_cells = cells_of(&file, &held, &ab);
    let (other, other_held) = pinned_levels(dir, &["s1", "s3"], &[a, c]).await;
    assert_eq!(
        plan_held(&ctx, &other, &other_held, Force::No).map(|_| ()),
        Err(PlanError::StoredCellUnknown {
            experiment: experiment.clone(), // BORROW: the next row reads the digest too
            cells: vec![ab_cells[1].clone()], // INDEX: two pins give two cells
        }),
        "the probe: the cell of `b` is the one no level of the plan answers"
    );

    // The resume: plan {a, b} again in its own store.
    let out = plan_held(&ctx, &file, &held, Force::No)
        .map_err(|error| error.to_string())
        .expect("a resume of the stored experiment plans");
    assert_eq!(
        (replayed(&out), out.experiment.to_string()),
        ((0, ab_cells.into_iter().collect()), experiment),
        "the resume: both stored cells are replayed"
    );

    // One tag on two commits: each stored level is found by its own level.
    let split = [git_pin(Some("v1"), '1'), git_pin(Some("v1"), '2')];
    let (_root, state, lock, experiment) = stored(dir, &["s1", "s2"], &split).await;
    let ctx = reference_ctx(&state, &lock);
    let (file, held) = pinned_levels(dir, &["s1", "s2"], &split).await;
    let out = plan_held(&ctx, &file, &held, Force::No)
        .map_err(|error| error.to_string())
        .expect("two levels of one tag each find their own cell");
    assert_eq!(
        (replayed(&out), out.experiment.to_string()),
        (
            (0, cells_of(&file, &held, &split).into_iter().collect()),
            experiment.clone() // BORROW: a later row reads the digest too
        ),
        "one tag on two commits: each stored cell answers the level of its own commit"
    );

    // The second of the two stored levels alone: the first answers it, but the second holds it
    // by its own pin, so the first answers nothing.
    let (second, second_held) = pinned_levels(dir, &["s2"], &split[1..]).await;
    assert_eq!(
        plan_held(&ctx, &second, &second_held, Force::No).map(|_| ()),
        Err(PlanError::StoredCellUnknown {
            experiment: experiment.clone(), // BORROW: the next row reads the digest too
            cells: vec![cells_of(&file, &held, &split)[0].clone()], // INDEX: two pins give two cells
        }),
        "a held level: the stored cell of the other commit is left unanswered"
    );

    // The first commit and a third: the second stored cell takes the level no pin holds, and
    // the commit its tag names is a re-checked fact.
    let third = [git_pin(Some("v1"), '1'), git_pin(Some("v1"), '3')];
    let (moved, moved_held) = pinned_levels(dir, &["s1", "s2"], &third).await;
    let refusal = plan_held(&ctx, &moved, &moved_held, Force::No);
    let Err(PlanError::Changed(deviations)) = refusal else {
        panic!("a moved commit of a shared tag is a changed fact, not {refusal:?}");
    };
    let paths: BTreeSet<&str> = deviations.iter().map(|d| d.path.as_str()).collect(); // BORROW: the set holds the deviation paths as text
    assert_eq!(
        paths,
        BTreeSet::from(["instructions.global.claude-code"]),
        "a moved commit: the deviation is the reference's pin"
    );
    assert_eq!(
        plan_held(&ctx, &moved, &moved_held, Force::Yes)
            .map(|out| out.experiment.to_string())
            .map_err(|error| error.to_string()),
        Ok(experiment),
        "a moved commit: `--force` replays the stored experiment"
    );

    // A moved tag that two fresh levels share: the stored cell answers both, and neither is its
    // own.
    let held_pin = [git_pin(Some("v1"), '1')];
    let (_root, state, lock, _) = stored(dir, &["s1"], &held_pin).await;
    let (one, one_held) = pinned_levels(dir, &["s1"], &held_pin).await;
    let both = [git_pin(Some("v1"), '2'), git_pin(Some("v1"), '3')];
    let (shared, shared_held) = pinned_levels(dir, &["s1", "s2"], &both).await;
    let refusal = plan_held(
        &reference_ctx(&state, &lock),
        &shared,
        &shared_held,
        Force::No,
    );
    let Err(PlanError::StoredCellAnswersMany { cell, mut answered }) = refusal else {
        panic!("a stored cell two fresh levels share answers both, not {refusal:?}");
    };
    answered.sort();
    let mut expected = cells_of(&shared, &shared_held, &both);
    expected.sort();
    assert_eq!(
        (cell, answered),
        (cells_of(&one, &one_held, &held_pin).remove(0), expected),
        "a moved tag: the stored cell names both fresh levels"
    );

    // Levels without a tag: the commit is the identity, so a level on another commit answers no
    // stored cell.
    let untagged = [git_pin(None, '1'), git_pin(None, '2')];
    let (_root, state, lock, experiment) = stored(dir, &["s1", "s2"], &untagged).await;
    let (file, held) = pinned_levels(dir, &["s1", "s2"], &untagged).await;
    let (edited, edited_held) = pinned_levels(
        dir,
        &["s1", "s2"],
        &[git_pin(None, '1'), git_pin(None, '3')],
    )
    .await;
    assert_eq!(
        plan_held(
            &reference_ctx(&state, &lock),
            &edited,
            &edited_held,
            Force::No
        )
        .map(|_| ()),
        Err(PlanError::StoredCellUnknown {
            experiment,
            cells: vec![cells_of(&file, &held, &untagged)[1].clone()], // INDEX: two pins give two cells
        }),
        "no tag: the stored cell of the second commit answers no level"
    );

    // A source that is no git checkout: its content is a fact, so edited content is a changed
    // fact of the stored cell, not another cell.
    let plain = [plain_pin('d'), plain_pin('e')];
    let (_root, state, lock, _) = stored(dir, &["s1", "s2"], &plain).await;
    let (edited, edited_held) =
        pinned_levels(dir, &["s1", "s2"], &[plain_pin('d'), plain_pin('f')]).await;
    let refusal = plan_held(
        &reference_ctx(&state, &lock),
        &edited,
        &edited_held,
        Force::No,
    );
    assert!(
        matches!(refusal, Err(PlanError::Changed(_))),
        "no git: edited content is a changed fact, not {refusal:?}"
    );
}
