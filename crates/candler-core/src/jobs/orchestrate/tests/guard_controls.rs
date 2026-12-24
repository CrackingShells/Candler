//! Guards for the session controls (R01 §Session runner): a job that runs a session cell
//! first checks that the instrument works, and only the instrument can refuse.
//!
//! The runner under test is a fake that returns the measures a harness would, so each row is a
//! broken or a working harness without a container. The real controls run in
//! `e2e/controls_e2e.rs`.

use crate::test_support as support;
use crate::test_support::driver::Graced;
use crate::test_support::session_rig as rig;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use candler_core::isolation::docker::{DockerCli, DockerError};
use candler_core::isolation::image::{base_tag, context_digest};
use candler_core::isolation::model::{ImageId, ImageInfo, Labels};
use candler_core::jobs::model::JobSpec;
use candler_core::jobs::orchestrate::controls::{
    Control, ControlContexts, ControlRunner, DockerControlRunner, Identity, Measures,
    control_digest,
};
use candler_core::jobs::orchestrate::gate_controls;
use candler_core::jobs::orchestrate::session::{JobHost, OrchestrateError};
use candler_core::runner::Runtime;
use candler_core::runner::evidence::Inputs;
use candler_core::runner::evidence::provenance::EvalInfra;
use candler_core::runner::evidence::session::ControlRef;
use candler_core::runner::exec::CellRun;
use candler_core::supervise::Supervisor;
use candler_schemas::primitives::Digest;
use futures::future::BoxFuture;
use serde_json::{Value, json};
use support::docker_fakes::RecordingDocker;
use support::job_orchestrate::{Rig, spec};
use support::run_plan::Facts;

/// The key the fake runner reports: the base image's content digits and the digest of the controls.
const BASE_SRC: &str = "0123456789ab";
const DIGEST_A: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const DIGEST_B: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// How a row of the gate table breaks the control it names.
type Fault = (Control, fn(Measures) -> Measures);

/// What the fake runner was asked, and what it answers.
struct Fake {
    digest: Mutex<String>,
    base_id: Mutex<String>,
    broken: Mutex<Option<Fault>>,
    identified: AtomicUsize,
    runs: Mutex<Vec<String>>,
}

impl Fake {
    fn new(digest: &str) -> Arc<Self> {
        Arc::new(Self {
            digest: Mutex::new(digest.to_owned()),
            base_id: Mutex::new(format!("sha256:{}", "1".repeat(64))),
            broken: Mutex::new(None),
            identified: AtomicUsize::new(0),
            runs: Mutex::new(Vec::new()),
        })
    }

    fn runs(&self) -> usize {
        self.runs.lock().expect("the log").len()
    }
}

/// How long the container takes to exist, in milliseconds: it passes between the run's
/// preparation (where `session.yielded_at_ms` starts counting) and the attempt's start (where
/// `run.duration_ms` starts), and here it is longer than the harness takes to exit.
const CREATION_MS: u64 = 4_000;

/// How long a working harness takes to exit after the end of input, in milliseconds.
const EXIT_MS: u64 = 300;

/// The measures of a working harness running `control`, read the way the runner reads a sealed
/// manifest: the script's turns, the last turn ending (after the C1 job) with the clocks of a
/// real run, `session.yielded_at_ms` counted from preparation and `run.duration_ms` from the
/// attempt, and the harness exiting `EXIT_MS` after the end of input at `idle_s`.
fn working(control: Control) -> Measures {
    let turn_end = if control == Control::C1 {
        20_500
    } else {
        1_100
    };
    let measured = [
        ("run.ended_by", json!({"kind": "completed"})),
        ("session.idle_s", json!(control.idle_s())),
        ("session.turns", json!(control.turns())),
        ("session.pending_at_end", json!([])),
        ("session.end", json!("closed")),
        ("session.close_forced", json!(false)),
        ("session.yielded_at_ms", json!(CREATION_MS + turn_end)),
        (
            "run.duration_ms",
            json!(turn_end + control.idle_s() * 1000 + EXIT_MS),
        ),
    ]
    .map(|(path, value)| json!({"path": path, "value": value}));
    Measures::from_manifest(&json!({"measured": measured}), true)
}

impl ControlRunner for Fake {
    fn identify<'a>(&'a self, _rt: &'a Runtime) -> BoxFuture<'a, Result<Identity, String>> {
        self.identified.fetch_add(1, Ordering::SeqCst);
        let digest: Digest = self
            .digest
            .lock()
            .expect("the digest")
            .parse()
            .expect("a digest");
        let base_id = self.base_id.lock().expect("the base id").clone();
        Box::pin(async move {
            Ok(Identity {
                base_src: BASE_SRC.to_owned(),
                base_id,
                control_digest: digest,
            })
        })
    }

    fn run<'a>(
        &'a self,
        _rt: &'a Runtime,
        identity: &'a Identity,
        harness: &'a Value,
        control: Control,
        _cancel: tokio::sync::watch::Receiver<Option<candler_core::jobs::model::JobCause>>,
    ) -> BoxFuture<'a, Result<Measures, String>> {
        self.runs
            .lock()
            .expect("the log")
            .push(format!("{identity:?} {harness} {control:?}"));
        let measures = match *self.broken.lock().expect("the fault") {
            Some((broken, mutate)) if broken == control => mutate(working(control)),
            _ => working(control),
        };
        Box::pin(async move { Ok(measures) })
    }
}

/// A host that holds the fake runner (or none) and nothing else.
struct Host(Option<Arc<Fake>>);

impl JobHost for Host {
    fn docker_cli(
        &self,
        _supervisor: Arc<Supervisor>,
        _record_dir: PathBuf,
    ) -> Result<DockerCli, DockerError> {
        Err(DockerError::Unavailable {
            detail: "no docker".to_owned(),
        })
    }

    fn gateway<'a>(
        &'a self,
        _rt: &'a Runtime,
        _spec: &'a JobSpec,
    ) -> BoxFuture<'a, Result<Arc<dyn candler_core::isolation::gateway::Gateway>, OrchestrateError>>
    {
        Box::pin(async {
            Err(OrchestrateError::Gateway {
                reason: "no gateway".to_owned(),
            })
        })
    }

    fn controls(&self) -> Result<Arc<dyn ControlRunner>, String> {
        let runner: Arc<dyn ControlRunner> = self.0.clone().ok_or("no runner")?;
        Ok(runner)
    }
}

/// The job's handle on its own stop.
fn ctl() -> candler_core::jobs::model::JobControl {
    candler_core::jobs::model::JobControl {
        cancel: Arc::new(tokio::sync::watch::channel(None).0),
    }
}

/// A cell of mode `mode` (`session` or `headless`) whose model is `model`.
fn cell(mode: &str, model: &str, idle: bool) -> CellRun {
    let mut values = vec![
        json!({"path": "budget.per_run.wall_s", "value": 60}),
        json!({"path": "isolation.image", "value": format!("sha256:{}", "5".repeat(64))}),
        json!({"path": "model.id", "value": model}),
    ];
    if idle {
        values.push(json!({"path": "runner.idle_s", "value": 60}));
    }
    values.push(json!({"path": "runner.mode", "value": mode}));
    let comparable = serde_json::from_value(json!({
        "values": values,
        "harness": {"name": "claude-code", "version": "2.1.311"},
        "snapshots": [],
        "inputs": [],
        "environments": [],
    }))
    .expect("a comparable");
    CellRun::new(
        comparable,
        DIGEST_A.parse().expect("a digest"),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Inputs::default(),
    )
}

/// A job whose cells are `cells`, over a fresh store.
fn job(cells: Vec<CellRun>) -> (Rig, Runtime, JobSpec) {
    let rig = Rig::new();
    let mut rt = rig.runtime();
    rt.cells = cells
        .into_iter()
        .map(|cell| (cell.comparable.digest(), Arc::new(cell)))
        .collect::<BTreeMap<_, _>>();
    let facts = Facts {
        secrets: Vec::new(),
        ..Facts::base()
    };
    let job_spec = spec(&["m"], &facts, 60, 1);
    (rig, rt, job_spec)
}

fn records(rt: &Runtime) -> Vec<String> {
    let dir = rt.store.layout().root().join("controls");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The harness the jobs' resolution names (`Facts::base`: `claude-code` at `2.1.0`).
const HARNESS: &str = "claude-code 2.1.0";

/// Guards: R01 §Session runner — a session job whose harness fails a control is refused
/// for session mode, naming the harness version and the control, and writes no record; a working
/// harness passes, whatever the clocks of its run say (its container takes longer to create than
/// it takes to exit, so the two clock origins of a run differ by more than the close); a job with
/// no session cell, and a session job on a host with no runner, never touch a control (the second
/// is refused, the first runs).
/// Oracle: the fake model's scripts by hand (c1: two turns, the last after the 20 s job; c2: one
/// turn) and the close rule (the input closes `idle_s` after the last turn, the harness leaves on
/// it): a harness that ignores EOF or never delivers a task notification fails the shape its row
/// breaks. The working run's measures are read from a manifest carrying both clocks as `drive`
/// counts them.
/// Bite: skip the turns check (the answers-twice and notification rows), the `end` check (the
/// turn-cap row), the pending check (the work-pending row), the forced-close check (the
/// ignores-end-of-input row), judge the close by subtracting `session.yielded_at_ms` from
/// `run.duration_ms` (the working row, whose clocks start apart), refuse for the model instead of
/// the harness version (every refusal row).
#[tokio::test]
async fn controls_refuse_a_broken_harness_only() {
    let rows: Vec<(&str, Option<Fault>, Option<&str>)> = vec![
        ("a working harness", None, None),
        (
            "c2 answers twice",
            Some((Control::C2, |m| Measures {
                turns: Some(2),
                ..m
            })),
            Some("c2"),
        ),
        (
            "c2 ends at the turn cap",
            Some((Control::C2, |m| Measures {
                end: Some("cap".to_owned()),
                ..m
            })),
            Some("c2"),
        ),
        (
            "c2 ignores end of input",
            Some((Control::C2, |m| Measures {
                close_forced: Some(true),
                ..m
            })),
            Some("c2"),
        ),
        (
            "c2 ran with another idle_s",
            Some((Control::C2, |m| Measures {
                idle_s: Some(60),
                ..m
            })),
            Some("c2"),
        ),
        (
            "c1 notifications are never delivered",
            Some((Control::C1, |m| Measures {
                turns: Some(1),
                ..m
            })),
            Some("c1"),
        ),
        (
            "c1 ends with work pending",
            Some((Control::C1, |m| Measures {
                nothing_pending: Some(false),
                ..m
            })),
            Some("c1"),
        ),
    ];
    for (name, fault, refused_control) in rows {
        let (_rig, mut rt, spec) = job(vec![cell("session", "m", true)]);
        let fake = Fake::new(DIGEST_A);
        *fake.broken.lock().expect("the fault") = fault;
        let host = Host(Some(Arc::clone(&fake)));
        let outcome = gate_controls(&mut rt, &spec, &host, &ctl()).await;
        match (outcome, refused_control) {
            (Ok(()), None) => {
                assert_eq!(records(&rt).len(), 1, "{name}: one record is written");
            }
            (
                Err(OrchestrateError::Controls {
                    harness, control, ..
                }),
                Some(expected),
            ) => {
                assert_eq!(harness, HARNESS, "{name}: names the harness version");
                assert_eq!(control, expected, "{name}: names the failed control");
                assert!(
                    records(&rt).is_empty(),
                    "{name}: a failing verdict writes nothing"
                );
            }
            (other, expected) => {
                panic!("{name}: got {other:?}, expected a refusal of {expected:?}")
            }
        }
    }

    // a job with only headless cells never identifies, runs or reads a control
    let (_rig, mut rt, spec) = job(vec![cell("headless", "m", false)]);
    let fake = Fake::new(DIGEST_A);
    gate_controls(&mut rt, &spec, &Host(Some(Arc::clone(&fake))), &ctl())
        .await
        .expect("headless is not gated");
    assert_eq!(
        fake.identified.load(Ordering::SeqCst),
        0,
        "headless: nothing identified"
    );
    assert_eq!(fake.runs(), 0, "headless: no control runs");
    assert!(records(&rt).is_empty(), "headless: no record is made");
    assert!(
        rt.cells.values().all(|cell| cell.control.is_none()),
        "headless: no record relied on"
    );

    // a session job on a host that cannot run controls is refused, not let through
    let (_rig, mut rt, spec) = job(vec![cell("session", "m", true)]);
    let refused = gate_controls(&mut rt, &spec, &Host(None), &ctl()).await;
    assert!(
        matches!(&refused, Err(OrchestrateError::Controls { control, .. }) if control == "setup"),
        "no runner: {refused:?}"
    );
}

/// Guards: R01 §Session runner — a passing record is reused without a re-run by the next
/// job on the same base image under the same controls, a changed control digest is another key and
/// re-runs, and every session cell of the job carries the record it relies on while a headless
/// cell of the same job carries none.
/// Oracle: the record's name is `<base content digits>-<first 16 hex of the control digest>.json`
/// below `controls/`, written by hand from the digests the fake reports; the cell's reference is
/// that path and the digest of the file's bytes, computed with `sha256sum` semantics by the test.
/// A base image rebuilt from the same sources (another image id) reuses the record.
/// Bite: refuse a record whose base image id differs (the rebuilt-base step fails), key the record on the base image alone (the changed digest row finds the old record),
/// or re-run on every job (the reuse row's run count grows).
#[tokio::test]
async fn controls_record_is_reused_until_the_control_changes() {
    let (_rig, mut rt, spec) = job(vec![
        cell("session", "m", true),
        cell("headless", "n", false),
    ]);
    let fake = Fake::new(DIGEST_A);
    let host = Host(Some(Arc::clone(&fake)));
    gate_controls(&mut rt, &spec, &host, &ctl())
        .await
        .expect("the first job passes");
    assert_eq!(fake.runs(), 2, "C1 and C2 ran once each");
    let name = format!("{BASE_SRC}-{}.json", "a".repeat(16));
    assert_eq!(
        records(&rt),
        vec![name.clone()],
        "one record, named by its key"
    );
    let bytes =
        std::fs::read(rt.store.layout().root().join("controls").join(&name)).expect("the record");
    let sealed = {
        use sha2::Digest as _;
        use std::fmt::Write as _;
        let mut text = String::from("sha256:");
        for byte in sha2::Sha256::digest(&bytes) {
            write!(text, "{byte:02x}").expect("a string write");
        }
        text
    };
    for cell in rt.cells.values() {
        let session = cell.comparable.values().iter().any(|value| {
            value.path().as_str() == "runner.mode"
                && value.value().is_some_and(|v| v.as_value() == "session")
        });
        match (&cell.control, session) {
            (Some(control), true) => {
                assert_eq!(control.path, format!("controls/{name}"));
                assert_eq!(control.digest.to_string(), sealed);
            }
            (None, false) => {}
            (found, session) => panic!("session {session} cell relies on {found:?}"),
        }
    }

    let (_rig2, mut again, _) = job(vec![cell("session", "m", true)]);
    // the second job shares the first job's store
    again.store = rt.store.clone();
    gate_controls(&mut again, &spec, &host, &ctl())
        .await
        .expect("the second job passes");
    assert_eq!(
        fake.runs(),
        2,
        "a record that is there is reused without a run"
    );
    // a base image rebuilt from the same sources has another id and the same content
    *fake.base_id.lock().expect("the base id") = format!("sha256:{}", "2".repeat(64));
    gate_controls(&mut again, &spec, &host, &ctl())
        .await
        .expect("the rebuilt base passes");
    assert_eq!(fake.runs(), 2, "a rebuilt base reuses the record");

    *fake.digest.lock().expect("the digest") = DIGEST_B.to_owned();
    gate_controls(&mut again, &spec, &host, &ctl())
        .await
        .expect("the third job passes");
    assert_eq!(
        fake.runs(),
        4,
        "a changed control digest runs both controls again"
    );
    assert_eq!(
        records(&rt).len(),
        2,
        "the old record stays, the new one is another key"
    );
}

/// Guards: R01 §Session runner — the record is keyed by the build that judges the controls: the
/// production runner's digest holds the bytes of the running executable and the commit and dirty
/// flag compiled into the program, each of which alone changes it, and neither the tag nor the
/// distance from it.
/// Oracle: the test binary's bytes read and digested here, a build identity written by hand, and
/// by hand which pairs of digests are equal.
/// Bite: in `identify`, digest the executable's path or pass a default build identity; in
/// `control_digest`, leave out `executable`, `commit` or `dirty`, or add `tag`.
#[tokio::test]
async fn controls_record_key_names_the_running_build() {
    let build = EvalInfra {
        tag: Some(String::from("v1.0.0")),
        commits_ahead: Some(3),
        commit: Some("c".repeat(40)),
        dirty: Some(false),
    };
    let sources = tempfile::tempdir().expect("a directory");
    let [base, fakemodel] = ["base", "fakemodel"].map(|name| {
        let context = sources.path().join(name);
        std::fs::create_dir(&context).expect("a directory");
        std::fs::write(context.join("Dockerfile"), format!("FROM {name}\n")).expect("a file");
        context
    });
    let tag = base_tag(&base, &[]).expect("the base tag");
    let image = ImageInfo::new(
        ImageId(format!("sha256:{}", "1".repeat(64))),
        Vec::new(),
        Labels::new(),
    );
    let (_rig, mut rt, _spec) = job(vec![cell("session", "m", true)]);
    rt.docker = Arc::new(RecordingDocker::new().with_image(&tag, image));
    rt.eval_infra = build.clone();
    let runner = DockerControlRunner::new(ControlContexts {
        base,
        base_build_args: Vec::new(),
        fakemodel: fakemodel.clone(),
        gateway: PathBuf::new(),
    });
    let identity = runner.identify(&rt).await.expect("an identity");

    let fake = context_digest(&fakemodel).expect("the fake model's digest");
    let exe = std::env::current_exe().expect("the test binary");
    let executable = Digest::of_bytes(&std::fs::read(exe).expect("its bytes"));
    let key = |executable: &Digest, build: &EvalInfra| {
        control_digest(fake.as_str(), executable, build).expect("a digest")
    };
    let running = key(&executable, &build);
    assert_eq!(identity.control_digest, running);

    assert_ne!(key(&Digest::of_bytes(b"another file"), &build), running);
    let mut other = build.clone();
    other.commit = Some("d".repeat(40));
    assert_ne!(key(&executable, &other), running, "another commit");
    let mut other = build.clone();
    other.dirty = Some(true);
    assert_ne!(key(&executable, &other), running, "a dirty tree");
    let mut other = build;
    other.tag = None;
    other.commits_ahead = None;
    assert_eq!(
        key(&executable, &other),
        running,
        "one commit, described otherwise"
    );
}

/// Guards: R01 §Session runner — no model's outcome or tool list reaches the control
/// verdict: the runner is given the base image, the harness and the control and nothing of any
/// cell's model, and two jobs that differ only in the model of their cells get the same record.
/// Oracle: the arguments the fake runner logs (by hand: identity, harness, control) and the
/// record names written for models that fail every task, call every tool or refuse.
/// Bite: pass the cell's `model.id` into the runner, or key the refusal on it (the logged
/// arguments name the model).
#[tokio::test]
async fn controls_never_model_reaches_the_verdict() {
    let mut names = Vec::new();
    for model in [
        "c1",
        "gpt-never-finishes",
        "refuses-every-task",
        "calls-every-tool",
    ] {
        let (_rig, mut rt, spec) = job(vec![cell("session", model, true)]);
        let fake = Fake::new(DIGEST_A);
        gate_controls(&mut rt, &spec, &Host(Some(Arc::clone(&fake))), &ctl())
            .await
            .unwrap_or_else(|error| panic!("{model}: {error}"));
        names.extend(records(&rt));
        let seen = fake.runs.lock().expect("the log").join("\n");
        assert!(
            !seen.contains(model) || model == "c1",
            "{model}: the runner saw the model: {seen}"
        );
        assert!(
            !seen.contains("model"),
            "{model}: the runner saw a model setting: {seen}"
        );
    }
    assert_eq!(names.len(), 4, "a record for each job");
    names.dedup();
    assert_eq!(names.len(), 1, "every model gets the same record");
}

/// The stub's script for c2's single turn, then end of input, then exit 0.
fn c2_script() -> Vec<Value> {
    let mut steps = rig::replay_of("c2", &BTreeMap::new());
    steps.push(rig::wait_eof(None));
    steps.push(rig::exit(0));
    steps
}

/// Guards: R01 §Session runner — a session run records the control record it relied on at
/// `session.control` (the record's path and the digest of its bytes), and a run that relied on
/// none records none.
/// Oracle: the reference the test gives the cell, read back from the sealed run's manifest.
/// Bite: leave `session.control` out of the run's measures (the first assertion fails), or record
/// it on a run that relied on none (the second).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn controls_recorded_on_the_session_run() {
    let reference = ControlRef {
        path: format!("controls/{BASE_SRC}-{}.json", "a".repeat(16)),
        digest: DIGEST_B.parse().expect("a digest"),
    };
    let values = rig::cell_values(&[]);
    let with = rig::run_controlled(
        &c2_script(),
        &values,
        Graced::session(true),
        None,
        Some(reference.clone()),
    )
    .await;
    with.outcome();
    assert_eq!(
        with.measured("session.control"),
        Some(json!({"path": reference.path, "digest": DIGEST_B})),
        "the run names its record"
    );
    let without = rig::run(&c2_script(), &values, Graced::session(true), None).await;
    without.outcome();
    assert_eq!(
        without.measured("session.control"),
        None,
        "no record, none named"
    );
    assert!(
        without.measured("session.turns").is_some(),
        "the run is a sealed session run"
    );
}
