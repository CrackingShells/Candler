//! Guards for the parity of the command line and the library: on one store, the JSON a verb
//! prints is the record its operation returns. One test per verb.
#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

use candler_core::experiment::request::ExperimentRequest;
use candler_core::jobs::dir::JobDir;
use candler_core::jobs::events::JobEvents;
use candler_core::ops::analyze::{AnalyzeOptions, analyze};
use candler_core::ops::context::Context;
use candler_core::ops::diff::{DiffOptions, diff};
use candler_core::ops::evaluate::report;
use candler_core::ops::events::events;
use candler_core::ops::ingest::ingest;
use candler_core::ops::inspect::{Inspected, inspect};
use candler_core::ops::kill::{kill, kill_targets};
use candler_core::ops::list_experiments::list_experiments;
use candler_core::ops::list_jobs::list_jobs;
use candler_core::ops::resolve::resolve;
use candler_core::ops::run::run;
use candler_core::ops::show::{rates, show};
use candler_core::ops::wait::wait;
use candler_core::store::Store;
use candler_core::store::outcome::OutcomeWriter;
use candler_core::supervise::EventSink;
use candler_schemas::execution::{EventPayload, JobEnd, JobRecord};
use candler_schemas::listing::JobStarted;
use candler_schemas::listing::ListedExperiment;
use candler_schemas::outcome::OutcomeRecord;
use candler_schemas::primitives::{JobId, NameVersion};
use candler_test_core::fixtures::ids::{digest_text, request};
use candler_test_core::fixtures::manifest::{CellSpec, RunSpec};
use candler_test_core::fixtures::store::seal;
use serde::Serialize;
use serde_json::{Value, json};

use crate::drivers;
use crate::guard_cli_evaluate::{candler, pool_plugin, project, sealed_world, suite_of};
use crate::support::cli_run;

/// The context of a library caller that names `store` and works in `home`.
fn context(home: &Path, store: &Path) -> Context {
    let mut context = Context::new(
        home.to_path_buf(),
        drivers::builtin().clone(),
        env!("CARGO_BIN_EXE_candler").into(),
    );
    context.store = Some(store.to_path_buf());
    context
}

/// Asserts that `candler --store <store> <args>`, run from `home`, prints `record`.
fn assert_prints<T: Serialize>(home: &Path, store: &Path, args: &[&str], record: &T) {
    assert_prints_exiting(0, home, store, args, record);
}

/// [`assert_prints`], for a call that exits `code`.
fn assert_prints_exiting<T: Serialize>(
    code: i32,
    home: &Path,
    store: &Path,
    args: &[&str],
    record: &T,
) {
    let out = Command::new(env!("CARGO_BIN_EXE_candler"))
        .current_dir(home)
        .env_remove("CANDLER_STORE")
        .arg("--store")
        .arg(store)
        .args(args)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let printed: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    let returned = serde_json::to_value(record).expect("the record serialises");
    assert_eq!(printed, returned, "{args:?}");
}

/// A store with two cells that differ in `plan.a`, one run each, and the outcomes of one gate
/// expectation under two evaluator versions: the second version turns the first cell's pass into
/// a fail.
fn graded_store(root: &Path) {
    let store = Store::init(root).expect("a store");
    for (plan_a, statuses) in [(1, ["pass", "fail"]), (2, ["fail", "fail"])] {
        let manifest = RunSpec::new(CellSpec::of(&[("plan.a", json!(plan_a))])).manifest();
        let run = manifest.run().clone(); // BORROW: the key is used after the manifest moves
        seal(&store, &manifest);
        for ((n, version), status) in [(1, "eval@1.0.0"), (2, "eval@2.0.0")]
            .into_iter()
            .zip(statuses)
        {
            let evaluator: NameVersion = version.parse().expect("name@version");
            let id = request(n);
            let record: OutcomeRecord = serde_json::from_value(json!({
                "run": {"cell": run.cell().to_string(), "replicate": run.replicate(), "attempt": run.attempt()},
                "expectation_id": "G1",
                "role": "gate",
                "evaluator": version,
                "instruments": [],
                "suite_entry_digest": digest_text('1'),
                "context_digest": digest_text('2'),
                "request_id": id.to_string(),
                "status": status,
                "weight": {"num": u32::from(status == "pass"), "den": 1},
                "evidence": [{"note": "seen"}],
            }))
            .expect("an outcome record");
            let mut writer =
                OutcomeWriter::create(&store, &run, &evaluator, &id).expect("a writer");
            writer.append(&record).expect("the record appends");
            writer.commit().expect("the outcomes commit");
        }
    }
}

/// Guards: what `candler show` prints is the record the `show` operation returns, for every
/// evaluator and for one.
/// Oracle: the operation's record, serialised.
/// Bite: a verb that changes a field before it prints, or passes the evaluator on wrongly.
#[tokio::test]
async fn show_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    graded_store(&root);
    let context = context(home, &root);

    let every = show(&context, None).await.expect("the operation");
    assert_prints(home, &root, &["show"], &every);
    let one = show(&context, Some("2.0.0")).await.expect("the operation");
    assert_prints(home, &root, &["show", "--evaluator", "2.0.0"], &one);
}

/// Guards: what `candler show --rates` prints is the record the `rates` operation returns.
/// Oracle: the operation's record, serialised.
/// Bite: a verb that changes a rate before it prints, or takes the other evaluator.
#[tokio::test]
async fn rates_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    graded_store(&root);

    let record = rates(&context(home, &root), Some("eval@1.0.0"))
        .await
        .expect("the operation");
    let args = ["show", "--rates", "--evaluator", "eval@1.0.0"];
    assert_prints(home, &root, &args, &record);
}

/// Guards: what `candler diff` prints is the record the `diff` operation returns, and a change it
/// counts is the exit 1 of the command line.
/// Oracle: the operation's record, serialised, and the one row the second version changed.
/// Bite: a verb that changes a field before it prints, swaps the two evaluators or exits 0.
#[tokio::test]
async fn diff_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    graded_store(&root);

    let options = DiffOptions::new("1.0.0".to_owned(), "2.0.0".to_owned());
    let record = diff(&context(home, &root), &options)
        .await
        .expect("the operation");
    assert_eq!(record.changed, 1);
    let args = ["diff", "--from", "1.0.0", "--to", "2.0.0"];
    assert_prints_exiting(1, home, &root, &args, &record);
}

/// Guards: what `candler analyze` prints is the record the `analyze` operation returns.
/// Oracle: the operation's record, serialised.
/// Bite: a verb that changes a field before it prints, or analyses the other evaluator.
#[tokio::test]
async fn analyze_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    graded_store(&root);

    let mut options = AnalyzeOptions::default();
    options.evaluator = Some("2.0.0".to_owned());
    let record = analyze(&context(home, &root), &options)
        .await
        .expect("the operation");
    let args = ["analyze", "--evaluator", "2.0.0"];
    assert_prints(home, &root, &args, &record);
}

/// Guards: `analyze` reads the experiment file after the store's outcomes and the evaluator, so a
/// bad store or evaluator is refused before a bad file, and the file's refusal names the path as
/// the caller gave it.
/// Oracle: the refusal codes of the contract and the path the test passes.
/// Bite: read the experiment file before the store is opened or the evaluator is chosen.
#[tokio::test]
async fn analyze_refuses_the_store_and_the_evaluator_before_the_experiment_file() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let empty = home.join("empty");
    Store::init(&empty).expect("a store");
    let graded = home.join("store");
    graded_store(&graded);

    for (root, evaluator, code) in [
        (&empty, "1.0.0", "analysis.no_outcomes"),
        (&graded, "9.9.9", "analysis.unknown_evaluator"),
        (&graded, "1.0.0", "analysis.experiment_unreadable"),
    ] {
        let mut options = AnalyzeOptions::default();
        options.evaluator = Some(evaluator.to_owned());
        options.experiment = Some("absent.toml".into());
        let refused = analyze(&context(home, root), &options)
            .await
            .expect_err("a refusal");
        let record = serde_json::to_value(refused.record()).expect("the record serialises");
        assert_eq!(record["code"], code, "{record}");
        if code == "analysis.experiment_unreadable" {
            assert_eq!(record["file"], "absent.toml", "{record}");
        }
    }
}

/// Guards: what `candler inspect` prints for a run and for a job is the record the `inspect`
/// operation returns to a library caller.
/// Oracle: the operation's record, serialised.
/// Bite: a verb that changes, adds or drops a field before it prints, or reads another store.
#[tokio::test]
async fn inspect_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    let store = Store::init(&root).expect("a store");
    let job: JobId = "018f2b3c-4d5e-7a6b-8c7d-000000000001"
        .parse()
        .expect("a job id");
    let manifest = RunSpec {
        job: Some(job.clone()), // BORROW: the manifest names the job
        ..RunSpec::new(CellSpec::of(&[("plan.a", json!(1))]))
    }
    .manifest();
    let run = manifest.run().to_string();
    seal(&store, &manifest);
    let record: JobRecord = serde_json::from_value(json!({
        "schema": "job-record/1",
        "id": job.to_string(),
        "supervisor": {"pid": 4242, "start": {"kind": "unavailable"}},
        "spec_digest": digest_text('b'),
        "state": "running",
    }))
    .expect("a job record");
    let dir = JobDir::create(store.layout(), job.clone(), &record).expect("the job directory");
    fs::write(dir.path().join("events.jsonl"), "").expect("the log");

    let context = context(home, &root);
    for target in [run, job.to_string()] {
        let found = inspect(&context, &target).await.expect("the operation");
        let args = ["inspect", target.as_str()];
        match found {
            Inspected::Run(record) => assert_prints(home, &root, &args, &record),
            Inspected::Job(record) => assert_prints(home, &root, &args, &record),
        }
    }
}

/// Guards: what `candler ps` prints is the record the `list_jobs` operation returns, and where a
/// row failed the operation returns that record with a failure, whose refusal is the one the verb
/// ends on with exit 2.
/// Oracle: the operation's record and the record of its failure, serialised.
/// Bite: an operation that returns no failure for a failed row, or a verb that changes the rows.
#[tokio::test]
async fn ps_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    Store::init(&root).expect("a store");
    fs::create_dir_all(root.join("jobs/not-a-job")).expect("a stray directory");

    let outcome = list_jobs(&context(home, &root))
        .await
        .expect("the operation");
    let failure = outcome.error.expect("the row failed").record();

    let out = Command::new(env!("CARGO_BIN_EXE_candler"))
        .current_dir(home)
        .env_remove("CANDLER_STORE")
        .arg("--store")
        .arg(&root)
        .arg("ps")
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let printed: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    assert_eq!(
        printed,
        serde_json::to_value(&outcome.record).expect("the record serialises")
    );
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(refusal.contains(failure.message()), "{refusal}");
}

/// Guards: the envelopes `events` yields for a job are the lines `candler watch` prints for it,
/// and `wait` returns the end its log holds, unrecovered.
/// Oracle: the operation's envelopes, serialised, and the reason of the end logged here.
/// Bite: a follower that drops or repeats an envelope, or a `wait` that reports a recovery of a
/// job that ended by itself.
#[tokio::test]
async fn watch_prints_the_events_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    let store = Store::init(&root).expect("a store");
    let id = "018f2b3c-4d5e-7a6b-8c7d-000000000002";
    let job: JobId = id.parse().expect("a job id");
    let record: JobRecord = serde_json::from_value(json!({
        "schema": "job-record/1",
        "id": id,
        "supervisor": {"pid": 4242, "start": {"kind": "unavailable"}},
        "spec_digest": digest_text('b'),
        "state": "running",
    }))
    .expect("a job record");
    let dir = JobDir::create(store.layout(), job.clone(), &record).expect("the job directory");
    JobEvents::open(&dir)
        .expect("the log")
        .emit(None, EventPayload::job_ended(JobEnd::Completed));

    let context = context(home, &root);
    let mut followed = events(&context, &job, true).await.expect("the operation");
    let mut yielded = Vec::new();
    while let Some(batch) = followed.next().await.expect("a batch") {
        yielded.extend(batch);
    }
    assert_eq!(yielded.len(), 1);
    assert_prints(home, &root, &["watch", id], &yielded.first());

    let waited = wait(&context, &job).await.expect("the operation");
    assert_eq!((waited.end, waited.recovered), (JobEnd::Completed, None));
}

/// The variable that gives [`resolve_library_child`] the file it writes its record to.
const RECORD_TO: &str = "CANDLER_TEST_RESOLVE_RECORD_TO";

/// The variable that names the secret of the parity row's experiment.
const PARITY_SECRET: &str = "PARITY_SECRET";

/// The values the parity row of `resolve` sets over the world's experiment.
const RESOLVE_SETS: [(&str, &str); 2] = [
    ("isolation.build.lock", "env.lock"),
    ("model.token_secret", PARITY_SECRET),
];

/// Gives `command` the working directory and the environment of a caller in `world`: its fake
/// docker, and no secret.
fn in_world(command: &mut Command, world: &cli_run::World) {
    command
        .current_dir(&world.work)
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()))
        .env("HOME", world.root.join("home"))
        .env("XDG_STATE_HOME", &world.state);
}

/// The re-exec entry of [`resolve_prints_the_record_of_the_operation`], which runs the operation
/// under the environment of its parent's choosing; it guards nothing itself and does nothing
/// unless [`RECORD_TO`] is set.
///
/// Guards: none (re-exec entry).
/// Oracle: none.
/// Bite: none.
#[tokio::test]
async fn resolve_library_child() {
    let Some(to) = std::env::var_os(RECORD_TO) else {
        return;
    };
    let cwd = std::env::current_dir().expect("a working directory");
    let store = cwd.join("parity-store");
    let request = ExperimentRequest {
        experiment: std::env::var_os("CANDLER_TEST_EXPERIMENT")
            .expect("the experiment")
            .into(),
        overrides: RESOLVE_SETS
            .iter()
            .map(|(path, value)| (path.parse().expect("a path"), (*value).to_owned()))
            .collect(),
    };
    let outcome = resolve(&context(&cwd, &store), &request)
        .await
        .expect("a record");
    let record = serde_json::to_vec(&outcome.record).expect("the record serialises");
    fs::write(to, record).expect("the record writes");
}

/// Guards: `resolve` prints the record of the operation, here the one of a resolution whose
/// checks fail, and exits 2.
///
/// Oracle: the record `candler_core::ops::resolve::resolve` returns in a process with the
/// environment of the binary: the fake docker of a world, without the experiment's secret.
///
/// Bite: print the failures without the record around them; print failures of the binary's own.
#[test]
fn resolve_prints_the_record_of_the_operation() {
    let world = cli_run::world();
    let store = world.work.join("parity-store");
    let returned = world.root.join("record.json");
    let mut binary = Command::new(env!("CARGO_BIN_EXE_candler"));
    binary
        .arg("resolve")
        .arg(&world.experiment)
        .arg("--store")
        .arg(&store);
    for (path, value) in RESOLVE_SETS {
        binary.arg("--set").arg(format!("{path}={value}"));
    }
    in_world(&mut binary, &world);
    let out = binary.output().expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");

    let mut child = Command::new(std::env::current_exe().expect("this test binary"));
    child.args(["--exact", "guard_op_parity::resolve_library_child"]);
    in_world(&mut child, &world);
    child
        .env(RECORD_TO, &returned)
        .env("CANDLER_TEST_EXPERIMENT", &world.experiment);
    let ran = child.output().expect("the child runs");
    assert!(ran.status.success(), "{ran:?}");

    let printed: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    let record: Value = serde_json::from_slice(&fs::read(&returned).expect("the record"))
        .expect("the record parses");
    assert_eq!(printed, record);
    world.remove();
}

/// The results folder of the mini-corpus and the rules that read it.
fn mini_corpus() -> (String, String) {
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    (
        format!("{crate_dir}/../candler-core/tests/fixtures/mini-corpus"),
        format!("{crate_dir}/tests/fixtures/cli/mini-corpus-rules.toml"),
    )
}

/// Guards: `ingest --rules` over several folders where a later one fails prints the record of each
/// folder before it, in order, and then refuses with exit 2: those folders are in the store.
/// Oracle: the mini-corpus, whose 6 runs and 136 records are counted by hand from its grading
/// files, given twice, and then a folder that does not exist.
/// Bite: an operation that answers with the error alone, or a verb that fails before it prints the
/// records, leaves stdout empty; a refusal that names the folder that was opened shows an
/// absolute path.
#[test]
fn ingest_prints_the_folders_done_before_a_later_one_fails() {
    let home = tempfile::tempdir().expect("a directory");
    let (corpus, rules) = mini_corpus();
    let out = Command::new(env!("CARGO_BIN_EXE_candler"))
        .current_dir(home.path())
        .env_remove("CANDLER_STORE")
        .args(["--store", "store", "ingest", "--rules", &rules])
        .args([corpus.as_str(), corpus.as_str(), "missing"])
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let printed: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let folder = json!({"schema": "ingest-report/1", "runs": 6, "records": 136});
    assert_eq!(printed, [folder.clone(), folder], "{out:?}");
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(refusal.contains("cannot read `missing/`"), "{refusal}");
}

/// Guards: `ingest` names a relative path as the caller wrote it, though it reads it under the
/// working directory.
/// Oracle: the empty directory the test makes, given as `./empty`.
/// Bite: a refusal that names the path that was opened shows an absolute one.
#[test]
fn ingest_names_a_relative_path_as_written() {
    let home = tempfile::tempdir().expect("a directory");
    fs::create_dir(home.path().join("empty")).expect("a directory");
    let out = Command::new(env!("CARGO_BIN_EXE_candler"))
        .current_dir(home.path())
        .env_remove("CANDLER_STORE")
        .args(["--store", "store", "ingest", "./empty"])
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(
        refusal.contains("`./empty` holds no raw trace stream"),
        "{refusal}"
    );
}

/// Guards: the JSON of `ingest` is the report of the operation, for raw trace directories and for
/// a results folder.
/// Oracle: the operation's report over one store and the binary's line over another that was also
/// empty, so both create the same runs.
/// Bite: a verb that prints a report of its own making, or an operation that sums otherwise,
/// differs from the other.
#[tokio::test]
async fn ingest_prints_the_record_of_the_operation() {
    let home = tempfile::tempdir().expect("a directory");
    let (corpus, rules) = mini_corpus();
    let traces = home.path().join("traces");
    fs::create_dir(&traces).expect("a directory");
    fs::write(traces.join("notes.jsonl"), "{}\n").expect("a skipped file");
    let stream =
        format!("{corpus}/synthetic_cell/_run_cache/with_skill/run-1/agent_stream.jsonl.gz");
    fs::copy(stream, traces.join("one.jsonl.gz")).expect("a stream");
    let calls: [(Option<&str>, &str, &[&str]); 2] = [
        (None, "traces", &["ingest", "traces"]),
        (
            Some(&rules),
            &corpus,
            &["ingest", "--rules", &rules, &corpus],
        ),
    ];
    for (n, (rules, path, args)) in calls.into_iter().enumerate() {
        let library = home.path().join(format!("library-{n}"));
        let outcome = ingest(
            &context(home.path(), &library),
            &[path.into()],
            rules.map(Path::new),
        )
        .await
        .expect("the operation");
        assert!(outcome.error.is_none(), "{:?}", outcome.error);
        let [report] = outcome.record.as_slice() else {
            panic!("one report, not {:?}", outcome.record);
        };
        assert!(report.runs > 0, "{report:?}");
        assert_prints(
            home.path(),
            &home.path().join(format!("cli-{n}")),
            args,
            report,
        );
    }
}

/// A copy, at `to`, of an experiment file of the `ls` fixtures.
fn put_experiment(to: &Path) {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/observe/ls/experiments/a.toml");
    fs::create_dir_all(to.parent().expect("a directory")).expect("the directory");
    fs::copy(fixture, to).expect("the fixture copies");
}

/// Guards: the JSON of `ls` is the list of the operation.
/// Oracle: the operation's record, which names the fixture experiment and a file that is none.
/// Bite: a verb that lists with a walk of its own, or prints another store, differs from it.
#[tokio::test]
async fn ls_prints_the_record_of_the_operation() {
    let dir = tempfile::tempdir().expect("a directory");
    // The record names absolute paths, and the binary's working directory is a resolved one.
    let home = fs::canonicalize(dir.path()).expect("the directory resolves");
    let store = home.join("store");
    Store::init(&store).expect("a store");
    put_experiment(&home.join("experiments/a.toml"));
    fs::write(home.join("experiments/notes.toml"), "note = 1\n").expect("another file");

    let record = list_experiments(&context(&home, &store), &[])
        .await
        .expect("the operation");

    assert_eq!(record.experiments.len(), 2, "{record:?}");
    assert_prints(&home, &store, &["ls"], &record);
}

/// Guards: an operation opens a relative path under the context's working directory, which is not
/// the process's: an experiment file, a rules file and a results folder.
/// Oracle: a directory that only the context names, which holds the three; the fixture experiment
/// declares 2 cells and the mini-corpus 6 runs.
/// Bite: a path opened as given finds nothing: the entry is skipped, or the call refused.
#[tokio::test]
async fn a_relative_path_is_read_under_the_working_directory_of_the_context() {
    let home = tempfile::tempdir().expect("a directory");
    let (corpus, rules) = mini_corpus();
    put_experiment(&home.path().join("elsewhere.toml"));
    fs::copy(rules, home.path().join("rules.toml")).expect("the rules copy");
    std::os::unix::fs::symlink(corpus, home.path().join("results")).expect("a link");
    let context = context(home.path(), &home.path().join("store"));

    let outcome = ingest(&context, &["results".into()], Some(Path::new("rules.toml")))
        .await
        .expect("the rules file reads");
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(outcome.record[0].runs, 6);

    let record = list_experiments(&context, &["elsewhere.toml".into()])
        .await
        .expect("the operation");
    assert!(
        matches!(
            record.experiments.as_slice(),
            [ListedExperiment::Experiment { cells: 2, .. }]
        ),
        "{record:?}"
    );
}

/// Guards: the JSON `candler kill` prints is the record of the stop, with the rows of a stop that
/// left a job behind.
///
/// Oracle: the record `kill` returns on the same store, which holds a job that had ended, left
/// alone by both calls, and a job directory with no record, which neither can stop.
///
/// Bite: the verb prints its text lines for the default format.
#[tokio::test]
async fn kill_prints_the_record_of_the_operation() {
    let world = tempfile::tempdir().expect("a directory");
    let store = world.path().join("store");
    let layout = Store::init(&store).expect("a store").layout().clone(); // BORROW: the layout outlives the store
    let job: JobId = "01890000-0000-7000-8000-000000000061"
        .parse()
        .expect("a job id");
    let record: JobRecord = serde_json::from_value(json!({
        "schema": "job-record/1",
        "id": job.to_string(),
        "supervisor": {"pid": 4242, "start": {"kind": "unavailable"}},
        "spec_digest": digest_text('0'),
        "state": "ended",
    }))
    .expect("a job record");
    let dir = JobDir::create(&layout, job, &record).expect("a job directory");
    let log = JobEvents::open(&dir).expect("the log");
    log.emit(None, EventPayload::job_started());
    log.emit(None, EventPayload::job_ended(JobEnd::Completed));
    fs::create_dir(store.join("jobs/01890000-0000-7000-8000-000000000062")).expect("a directory");
    let context = context(world.path(), &store);
    let targets = kill_targets(&context, None).await.expect("the targets");
    let outcome = kill(&context, &targets).await.expect("the stop");
    assert_eq!(outcome.record.jobs.len(), 2);
    assert!(outcome.error.is_some());
    assert_prints_exiting(
        2,
        world.path(),
        &store,
        &["kill", "--all", "-y"],
        &outcome.record,
    );
}

/// Guards: a bad request is refused alike by the library and the verb: one `refusal/1`, which
/// names the file as the caller gave it, or the pointer into the document when there is one.
///
/// Oracle: the record `candler_core::ops::resolve::resolve` returns for the same file; the file
/// name the test chose and the pointer of the factor it added.
///
/// Bite: open the file as given in place of under the caller's directory; drop the file or the
/// pointer from the verb's record.
#[tokio::test]
async fn a_bad_request_is_refused_alike() {
    let world = cli_run::world();
    let home = world.work.as_path();
    let store = home.join("store");
    let experiment = fs::read_to_string(&world.experiment).expect("the experiment");
    let unknown = format!("{experiment}\n[[factors]]\npath = \"zzz.other\"\nlevels = [1, 2]\n");
    for (text, place, named) in [
        ("replicates = [\n", "file", "bad.toml"),
        (unknown.as_str(), "path", "/factors/1/path"),
    ] {
        fs::write(home.join("bad.toml"), text).expect("the experiment writes");
        let request = ExperimentRequest {
            experiment: "bad.toml".into(),
            overrides: Vec::new(),
        };
        let Err(error) = resolve(&context(home, &store), &request).await else {
            panic!("{place}: the request is bad");
        };
        let out = Command::new(env!("CARGO_BIN_EXE_candler"))
            .current_dir(home)
            .arg("--store")
            .arg(&store)
            .args(["resolve", "bad.toml"])
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let printed: Value = serde_json::from_slice(&out.stderr).expect("one record");
        let returned = serde_json::to_value(error.record()).expect("the record serialises");
        assert_eq!(printed, returned, "{place}");
        assert_eq!(printed[place], json!(named), "{printed}");
    }
    world.remove();
}

/// The values the parity row of `run` sets over the world's experiment.
fn run_sets() -> [(&'static str, String); 2] {
    [
        ("isolation.build.lock", "env.lock".to_owned()),
        ("model.token_secret", cli_run::SECRET_NAME.to_owned()),
    ]
}

/// The re-exec entry of [`run_prints_the_record_of_the_operation`], as [`resolve_library_child`]
/// is of its row.
///
/// Guards: none (re-exec entry).
/// Oracle: none.
/// Bite: none.
#[tokio::test]
async fn run_library_child() {
    let Some(to) = std::env::var_os(RECORD_TO) else {
        return;
    };
    let cwd = std::env::current_dir().expect("a working directory");
    let request = ExperimentRequest {
        experiment: std::env::var_os("CANDLER_TEST_EXPERIMENT")
            .expect("the experiment")
            .into(),
        overrides: run_sets()
            .into_iter()
            .map(|(path, value)| (path.parse().expect("a path"), value))
            .collect(),
    };
    let started = run(&context(&cwd, &cwd.join("library-store")), &request, false)
        .await
        .expect("a started job");
    let record = serde_json::to_vec(&started).expect("the record serialises");
    fs::write(to, record).expect("the record writes");
}

/// Guards: `run` prints the record of the operation, which names a job of the store the call
/// used, and `--format text` prints that id alone.
///
/// Oracle: the record `candler_core::ops::run::run` returns in a process with the environment of
/// the binary; two calls start two jobs, so each id is checked against its own store.
///
/// Bite: print the bare id without the record around it; print the record under `--format text`.
#[tokio::test]
async fn run_prints_the_record_of_the_operation() {
    let world = cli_run::world();
    let returned = world.root.join("record.json");
    let binary = |store: &str, extra: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_candler"));
        command
            .arg("run")
            .arg(&world.experiment)
            .arg("--store")
            .arg(world.work.join(store))
            .args(extra);
        for (path, value) in run_sets() {
            command.arg("--set").arg(format!("{path}={value}"));
        }
        in_world(&mut command, &world);
        command.env(cli_run::SECRET_NAME, "fixture-token-0123456789");
        let out = command.output().expect("the binary runs");
        assert!(out.status.success(), "{out:?}");
        out.stdout
    };
    let printed: JobStarted =
        serde_json::from_slice(&binary("binary-store", &[])).expect("one record");
    let text = String::from_utf8(binary("text-store", &["--format", "text"])).expect("text");
    let worded: JobId = text.trim_end_matches('\n').parse().expect("a bare id");

    let mut child = Command::new(std::env::current_exe().expect("this test binary"));
    child.args(["--exact", "guard_op_parity::run_library_child"]);
    in_world(&mut child, &world);
    child
        .env(cli_run::SECRET_NAME, "fixture-token-0123456789")
        .env(RECORD_TO, &returned)
        .env("CANDLER_TEST_EXPERIMENT", &world.experiment);
    let ran = child.output().expect("the child runs");
    assert!(ran.status.success(), "{ran:?}");
    let record: JobStarted = serde_json::from_slice(&fs::read(&returned).expect("the record"))
        .expect("the record parses");

    // each waits for its job, so no supervisor is left when the world is removed
    for (store, job) in [
        ("binary-store", printed.job),
        ("text-store", worded),
        ("library-store", record.job),
    ] {
        let context = context(&world.work, &world.work.join(store));
        wait(&context, &job)
            .await
            .expect("the job is in its store and ends");
    }
    world.remove();
}

/// Guards: what `candler evaluate` prints is the record the `report` operation returns for the job
/// it started, and `--format text` prints the report without the record's marker and job.
///
/// Oracle: the record `candler_core::ops::evaluate::report` returns for the printed job; the four
/// keys of the report the job writes.
///
/// Bite: print the job's file as it is (no marker, no job); print the record under `--format text`.
#[tokio::test]
async fn evaluate_prints_the_record_of_the_operation() {
    let (world, run_job) = sealed_world();
    pool_plugin(&world);
    let suite = suite_of(&world, "suite_pool_ok.toml", &[]);
    let project = project(&world, "project", &["../plugin"]);
    let binary = |extra: &[&str]| {
        let out = candler(&world, &project)
            .arg("evaluate")
            .arg(&suite)
            .args(extra)
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        serde_json::from_slice::<Value>(&out.stdout).expect("one JSON document")
    };

    let printed = binary(&[]);
    let job: JobId = printed["job"]
        .as_str()
        .expect("the record names its job")
        .parse()
        .expect("a job id");
    let library = context(&project, &world.store());
    let waited = wait(&library, &job).await.expect("the job has ended");
    let outcome = report(&library, &job, waited).await.expect("a report");
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(
        printed,
        serde_json::to_value(&outcome.record).expect("the record serialises")
    );

    // The runs of the run job are graded again, so that the report holds requests.
    let text = binary(&[run_job.to_string().as_str(), "--format", "text"]);
    let keys: Vec<&str> = text
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["counts", "failed_requests", "outcome_files", "request_ids"]
    );
    assert_ne!(text["request_ids"], json!([]), "{text}");
    world.remove();
}
