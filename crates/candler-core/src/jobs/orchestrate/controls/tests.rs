//! The real-Docker guard of the trace's starting context: the production controls run loop, behind
//! the production gateway sidecar and against the scripted fake model, stores a trace whose first
//! event is the gateway's context line. The test removes, by exact id, the images it made, and
//! checks that it left no container.
//!
//! The scripted run leaves its work directory in place so that the test can read the stored trace;
//! that entry is the module's own `run_in`, not part of the crate's surface.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use candler_harness::driver::HarnessDriver;
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::{JobId, RunKey};
use candler_schemas::raw::FrameData;
use candler_schemas::trace::{EventKind, TraceFile};
use serde_json::{Value, json};
use tokio::sync::watch;

use super::{
    ControlContexts, ControlRunner as _, DockerControlRunner, Identity, Measures, Scripted,
};
use crate::frames::FrameReader;
use crate::isolation::docker::{ClientEnv, DockerCli};
use crate::isolation::driver::DockerDriver as _;
use crate::isolation::image::{
    DockerImageService, ImageAssets, base_tag, context_digest, sidecar_tag,
};
use crate::isolation::model::{BuildRequest, ImageRef, Labels};
use crate::jobs::model::JobCause;
use crate::jobs::slots::Slots;
use crate::resolve::reference::PinStore;
use crate::runner::Runtime;
use crate::runner::evidence::provenance::EvalInfra;
use crate::store::Store;
use crate::supervise::{EventSink, Supervisor};

/// An event sink that drops what it is given.
struct Silent;

impl EventSink for Silent {
    fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
}

/// The build context of the gateway sidecar.
const SIDECAR_CONTEXT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/docker/gateway");

/// Whether `docker` ran `args` to success, and what it printed.
fn docker(args: &[&str]) -> (bool, String) {
    let out = std::process::Command::new("docker")
        .args(args)
        .output()
        .expect("docker runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(), // BORROW: .into_owned() gives the text its own copy
    )
}

/// The id of the image `reference`, when docker holds it.
fn image_id(reference: &str) -> Option<String> {
    let (ok, out) = docker(&["image", "inspect", "--format", "{{.Id}}", reference]);
    ok.then(|| out.trim().to_owned()) // BORROW: .to_owned() gives the id its own text
}

/// A job id with random digits, so that its containers and networks are its own.
fn random_job() -> JobId {
    uuid::Uuid::now_v7().to_string().parse().expect("a job id")
}

/// The production controls' world for one harness: the agent base image, the fake model's image,
/// the production gateway sidecar's image, and a runtime over them. Dropping it removes, by exact
/// id, the images this world made, and [`World::finish`] checks that no container of its job is left.
struct World {
    dir: tempfile::TempDir,
    rt: Runtime,
    runner: DockerControlRunner,
    harness: Value,
    sidecar: (String, bool),
    fake_tag: String,
    fake_made: bool,
    base: ImageRef,
    base_made: bool,
}

impl World {
    /// Builds the world for `driver`, whose base image is built from `base_dir` below `assets/docker`.
    async fn new(
        driver: Arc<dyn HarnessDriver>, // TRAIT_OBJECT: the driver is chosen at run time
        base_dir: &str,
    ) -> Self {
        let base_context = format!(
            "{}/../../assets/docker/{base_dir}",
            env!("CARGO_MANIFEST_DIR")
        );
        let fake_context = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/docker/fakemodel");
        let dir = tempfile::tempdir().expect("a scratch directory");
        let records = dir.path().join("records");
        let slots = dir.path().join("slots");
        for sub in [&records, &slots] {
            std::fs::create_dir_all(sub).expect("a directory");
        }
        // TRAIT_OBJECT: the supervisor takes its sink as a trait object
        let sink: Arc<dyn EventSink> = Arc::new(Silent);
        let supervisor = Arc::new(Supervisor::new(Arc::clone(&sink)));
        let env = ClientEnv::from_process();
        let cli = DockerCli::new(Arc::clone(&supervisor), env.clone(), records) // BORROW: .clone() gives the client its own environment
            .expect("a docker client");

        // The production gateway reads the sidecar under the tag of its build context.
        let sidecar_tag = sidecar_tag(Path::new(SIDECAR_CONTEXT)).expect("a tag");
        let sidecar_made = cli
            .image_inspect(&sidecar_tag)
            .await
            .expect("an inspect")
            .is_none();
        let sidecar_id = if sidecar_made {
            cli.build(&BuildRequest {
                context: PathBuf::from(SIDECAR_CONTEXT),
                tag: sidecar_tag.clone(), // BORROW: .clone() keeps the tag for the label
                build_args: Vec::new(),
                labels: Labels::new(),
            })
            .await
            .expect("the sidecar builds")
            .id
            .0
        } else {
            image_id(&sidecar_tag).expect("the sidecar's id")
        };
        let fake_tag = format!(
            "candler-fakemodel:src-{}",
            context_digest(Path::new(fake_context))
                .expect("the fake's digest")
                .get(..12)
                .expect("twelve digits")
        );
        let fake_made = image_id(&fake_tag).is_none();
        let base_args = driver.base_image().build_args;
        let base_tag = base_tag(Path::new(&base_context), &base_args).expect("a tag");
        let base_made = image_id(&base_tag).is_none();
        let service = DockerImageService::new(
            Arc::clone(&supervisor),
            cli,
            env,
            ImageAssets {
                base_context: PathBuf::from(&base_context),
                env_context: dir.path().join("env"),
                store_root: dir.path().join("image-store"),
            },
            Arc::clone(&driver),
        );
        let base = service.base().await.expect("the agent base image builds");
        let (_, version) = docker(&[
            "image",
            "inspect",
            "--format",
            "{{index .Config.Labels \"candler.cc_version\"}}",
            &base.id.0,
        ]);

        let cli = DockerCli::new(
            Arc::clone(&supervisor),
            ClientEnv::from_process(),
            dir.path().join("records"),
        )
        .expect("a docker client");
        let rt = Runtime {
            supervisor: Arc::clone(&supervisor),
            store: Store::init(&dir.path().join("store")).expect("a store"),
            sink,
            slots: Slots::open(&slots, 2).expect("the slots"),
            docker: Arc::new(cli),
            isolation: None,
            gateway: None,
            job: random_job(),
            driver: Arc::clone(&driver),
            pins: Arc::new(PinStore::new(supervisor)),
            cells: std::collections::BTreeMap::new(),
            eval_infra: EvalInfra::default(),
        };
        let runner = DockerControlRunner::new(ControlContexts {
            base: base_context.into(),
            base_build_args: base_args,
            fakemodel: fake_context.into(),
            gateway: SIDECAR_CONTEXT.into(),
        });
        Self {
            dir,
            rt,
            runner,
            harness: json!({"name": driver.id().to_string(), "version": version.trim()}),
            sidecar: (sidecar_id, sidecar_made),
            fake_tag,
            fake_made,
            base,
            base_made,
        }
    }

    /// Checks that no container of the job is left behind, then removes the images (by [`Drop`]).
    fn finish(self) {
        for key in ["candler.job", "candler.control_job"] {
            let label = format!("label={key}={}", self.rt.job);
            let (_, left) = docker(&["ps", "-aq", "--filter", &label]);
            assert_eq!(
                left.trim(),
                "",
                "no container of the job is left behind ({key})"
            );
        }
    }
}

impl Drop for World {
    /// Removes, by exact id, the images this world made, whether the test ended or panicked.
    fn drop(&mut self) {
        let fake = self.fake_made.then(|| image_id(&self.fake_tag)).flatten();
        let sidecar = self.sidecar.1.then(|| self.sidecar.0.clone()); // BORROW: .clone() copies the id out
        let base = self.base_made.then(|| self.base.id.0.clone()); // BORROW: .clone() copies the id out
        for id in [fake, sidecar, base].into_iter().flatten() {
            if !docker(&["image", "rm", &id]).0 {
                eprintln!("the test image {id} was not removed");
            }
        }
    }
}

impl DockerControlRunner {
    /// Runs `scripted` through the harness with its scratch store below `work`. The directory is
    /// left in place, so that the caller can read what the run stored; the caller removes it.
    ///
    /// # Errors
    /// The step that failed, in words.
    async fn run_in(
        &self,
        rt: &Runtime,
        identity: &Identity,
        harness: &Value,
        scripted: &Scripted<'_>,
        cancel: watch::Receiver<Option<JobCause>>,
        work: PathBuf,
    ) -> Result<Measures, String> {
        let mut world = super::World { work, fake: None };
        self.drive(rt, identity, harness, scripted, cancel, &mut world)
            .await
    }
}

/// The files named `name` below `dir`.
fn files_below(dir: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)
        .expect("a readable directory")
        .flatten()
    {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_below(&path, name));
        } else if path.file_name().is_some_and(|found| found == name) {
            found.push(path);
        }
    }
    found
}

/// A stored trace and the lines of the gateway stream its first event points into.
struct Stored {
    trace: TraceFile,
    lines: Vec<Value>,
}
/// The trace the production run loop stores for the fake model's script `c2` through `driver`, run
/// behind the real gateway against the scripted fake model, with the gateway's stored lines.
async fn stored_trace(
    driver: Arc<dyn HarnessDriver>, // TRAIT_OBJECT: the driver is chosen at run time
    base_dir: &str,
    settings: Vec<(&'static str, Value)>,
) -> Stored {
    let world = World::new(driver, base_dir).await;
    let identity = world
        .runner
        .identify(&world.rt)
        .await
        .expect("the base image is identified");
    let work = world.dir.path().join("trace-work");
    let (_cancel, watch) = tokio::sync::watch::channel(None);
    let ran = world
        .runner
        .run_in(
            &world.rt,
            &identity,
            &world.harness,
            &Scripted {
                script: "c2",
                settings,
            },
            watch,
            work.clone(),
        )
        .await;
    let traces = files_below(&work, "trace.jsonl");
    let bytes = traces
        .first()
        .map(|path| std::fs::read(path).expect("the trace"));
    let trace = bytes
        .as_deref()
        .map(|bytes| TraceFile::read(bytes).expect("the stored trace reads"));
    let lines = trace
        .as_ref()
        .and_then(|trace| trace.events().first())
        .map(|first| {
            let stream = format!("{}.jsonl.gz", first.event.raw_ref.stream);
            let file = files_below(&work, &stream);
            FrameReader::open(file.first().expect("the gateway stream is stored"))
                .expect("the stream opens")
                .map(|frame| {
                    let FrameData::Text { text } = frame.expect("a frame").data else {
                        panic!("a frame that is not text");
                    };
                    serde_json::from_str(&text).expect("a JSON line")
                })
                .collect::<Vec<Value>>()
        })
        .unwrap_or_default();
    world.finish();
    ran.expect("the control ran");
    Stored {
        trace: trace.expect("the run stored a trace"),
        lines,
    }
}

/// The problems with the stored trace's first event: it is not `context_start`, not seq 0, not the
/// gateway's line of the lowest sequence number among the requests with tools, different from that
/// line, or empty or not ending in the prompt.
fn check(harness: &str, stored: &Stored) -> Vec<String> {
    let Some(first) = stored.trace.events().first() else {
        return vec![format!("{harness}: the trace has no events")];
    };
    let EventKind::ContextStart {
        system,
        first_message,
        ..
    } = &first.event.kind
    else {
        return vec![format!(
            "{harness}: the first event is not context_start: {:?}",
            first.event.kind
        )];
    };
    let mut problems = Vec::new();
    let frame = usize::try_from(first.event.raw_ref.frame).expect("a small frame index");
    let line = stored.lines.get(frame);
    let tooled = stored
        .lines
        .iter()
        .filter(|line| {
            line["tools"]
                .as_array()
                .is_some_and(|tools| !tools.is_empty())
        })
        .filter_map(|line| line["seq"].as_u64())
        .min();
    if first.event.seq != 0 {
        problems.push(format!(
            "{harness}: the first event has seq {}",
            first.event.seq
        ));
    }
    if line.and_then(|line| line["seq"].as_u64()) != tooled || tooled.is_none() {
        problems.push(format!(
            "{harness}: the event is the gateway's line {line:?}, not the first request with tools ({tooled:?})"
        ));
    }
    let context = line.map(|line| &line["context"]);
    if context.and_then(|context| context["system"].as_str()) != Some(system.as_str()) // BORROW: explicit .as_str()
        || context.and_then(|context| context["first_message"].as_str())
            != Some(first_message.as_str())
    // BORROW: explicit .as_str()
    {
        problems.push(format!(
            "{harness}: the event differs from the gateway's line"
        ));
    }
    if system.is_empty() || !first_message.ends_with("go") {
        problems.push(format!(
            "{harness}: system {} chars, first message {first_message:.100}",
            system.len()
        ));
    }
    problems
}

/// Guards: the live trace proof — a run of the real Claude Code and a run of the real `OpenCode`,
/// each behind the real gateway against the scripted fake model, store a trace whose first event is
/// `context_start`, equal to the line the gateway recorded for the run's first request that
/// carries tools (on `OpenCode` that is not its title request) and ending in the prompt. The two
/// harnesses run one after the other, because both use the one fake model image.
/// Oracle: the gateway's stored census lines of the same run, read from the run's raw file, and the
/// prompt `go` the cell sent.
/// Bite: record the first request instead of the first request with tools (`OpenCode`'s title
/// request has no tools), or leave the event out of the trace.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker; run with --run-ignored only"]
async fn trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses() {
    let claude = stored_trace(
        Arc::new(ClaudeCodeDriver::new()),
        "base",
        vec![
            ("runner.idle_s", json!(2)),
            ("runner.mode", json!("session")),
        ],
    )
    .await;
    let opencode = stored_trace(Arc::new(OpenCodeDriver::new()), "base-opencode", Vec::new()).await;
    let mut problems = check("claude-code", &claude);
    problems.extend(check("opencode", &opencode));
    assert!(problems.is_empty(), "{problems:#?}");
}
