//! Helpers for the guards of job orchestration: builders and fixtures, never expected values.
//!
//! The world of a job here is a store in a temporary directory, a PATH-fake docker client behind a
//! wrapper script, a gateway that serves nothing, and a harness that describes a command and
//! reads nothing. The fake client's `run` verb is the agent container: it lives for the time its
//! `run.delay` file names, or until the file its `run.release` names exists.
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use candler_core::isolation::container::DockerIsolation;
use candler_core::isolation::container::sweeper::ContainerSweeper;
use candler_core::isolation::docker::{ClientEnv, DockerCli, DockerError};
use candler_core::isolation::driver::DockerDriver;
use candler_core::isolation::gateway::{
    Gateway, GatewayError, GatewaySignal, GatewayStart, GatewayStatus,
};
use candler_core::isolation::image::PackageReadings;
use candler_core::isolation::model::{
    ContainerOutcome, ContainerPlan, ContainerRef, GatewayHandle, ImageRef, Labels, NetworkName,
};
use candler_core::isolation::testing::ProbingIsolation;
use candler_core::isolation::{
    EndFacts, IsolatedRequest, Isolation, IsolationError, RunOutputs, StartProbe,
};
use candler_core::jobs::dir::JobDir;
use candler_core::jobs::model::{JobCause, JobControl, JobOutcome, JobSpec};
use candler_core::jobs::orchestrate::orchestrate_with;
use candler_core::jobs::orchestrate::schedule::{Clock, wall_clock};
use candler_core::jobs::orchestrate::session::{JobHost, OrchestrateError};
use candler_core::jobs::slots::Slots;
use candler_core::resolve::reference::PinStore;
use candler_core::runner::Runtime;
use candler_core::runner::evidence::provenance::EvalInfra;
use candler_core::store::Store;
use candler_core::supervise::spawn::SpawnRequest;
use candler_core::supervise::stop::Exit;
use candler_core::supervise::{EventSink, Supervisor};
use candler_core::testing::fakes::Silent;
use candler_harness::driver::{DriverError, HarnessDriver, Plan};
use candler_harness::reader::TraceReader;
use candler_harness::spec::{
    AgentSetting, Answer, Cell, CollectSpec, CommandSpec, DriverFact, GatewayEnv, HarnessId,
    Observed, Prepared, ProcessExit, StopSignal, StopSpec, Workspace,
};
use candler_schemas::execution::{Budget, ExperimentFile, JobState};
use candler_schemas::primitives::{ContainerId, JobId, Marker, RunKey};
use candler_schemas::raw::StreamName;
use candler_schemas::trace::{EndedBy, Session};
use futures::future::BoxFuture;
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::watch;

use super::job_store::job_record;
use super::run_plan::{Facts, fresh_store, resolution};
use candler_core::testing::ids::job as job_id;

/// The container id the fake gateway reports: twelve lowercase hex digits.
const GATEWAY_CID: &str = "0123456789ab";

/// A gateway that starts instantly, serves, and saw nothing of any run.
pub struct FakeGateway;

impl Gateway for FakeGateway {
    fn start<'a>(
        &'a self,
        _sup: &'a Supervisor,
        // TRAIT_OBJECT: the driver is docker, or a fake in tests
        _docker: &'a dyn DockerDriver,
        request: GatewayStart<'a>,
    ) -> BoxFuture<'a, Result<GatewayHandle, GatewayError>> {
        Box::pin(async move {
            // Provenance: the label names of the container model, as a real sidecar carries them.
            let labels = Labels::new()
                // BORROW: explicit .as_str() instead of Deref coercion
                .with("candler.job", request.job.as_str())
                .with("candler.role", "gateway");
            let container = ContainerRef::new(
                GATEWAY_CID.parse().expect("a container id"),
                labels,
                "2026-11-06T10:00:00Z".parse().expect("a timestamp"),
            );
            let handle = GatewayHandle::new(
                container,
                url::Url::parse("http://gateway:8080").expect("a url"),
                NetworkName::for_job(request.job),
                NetworkName::egress_for_job(request.job),
                String::from("dummy-token"),
            )
            .expect("a gateway handle");
            Ok(handle)
        })
    }

    fn probe<'a>(&'a self, _handle: &'a GatewayHandle) -> BoxFuture<'a, GatewayStatus> {
        Box::pin(async { GatewayStatus::Ready })
    }

    fn run_signals<'a>(
        &'a self,
        _handle: &'a GatewayHandle,
        _run: &'a RunKey,
        _since: std::time::SystemTime,
    ) -> BoxFuture<'a, Result<Vec<GatewaySignal>, GatewayError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

/// What the fake run leaves behind: no container, so nothing to inspect.
struct NoContainer;

impl EndFacts for NoContainer {
    fn final_inspect(&self) -> Option<ContainerOutcome> {
        None
    }
}

/// The name, in the canned directory, of the file whose existence lets a fake agent exit by itself.
pub const AGENT_RELEASE: &str = "agent.release";

/// How long the fake client's agent lives.
#[derive(Clone, Debug)]
pub enum Until {
    /// The agent exits at once.
    Exit,
    /// The agent stays up until the file of this name, in the canned directory, exists; it exits at
    /// once when it is stopped.
    Release(String),
}

/// An agent container the fake client creates: its `create` prints `cid`, and its `start -a`
/// prints `stdout` and exits when `until` says. The container exists only in the scripted
/// answers of the fake client.
pub struct FakeAgent {
    /// The id the fake client's `create` prints.
    pub cid: ContainerId,
    /// How long the run lives.
    pub until: Until,
    /// The sweeper the run's stop hook sweeps through; no hook is attached when `None`.
    // TRAIT_OBJECT: the sweeper is a recording fake in tests
    pub sweeper: Option<Arc<dyn ContainerSweeper>>,
    /// What the run prints on its standard output before it sleeps.
    pub stdout: String,
}

/// The isolation of a job over the fake client: the real plan, a run that is the fake client's
/// `run` verb, and a destroy with nothing to destroy. With a [`FakeAgent`] the real isolation
/// creates, records, attaches to and destroys the container the fake client names.
pub struct Placed {
    inner: DockerIsolation,
    docker: PathBuf,
    agent: Option<Arc<FakeAgent>>,
}

impl Isolation for Placed {
    fn plan(
        &self,
        cell: &Cell<'_>,
        workspace: &Workspace<'_>,
    ) -> Result<ContainerPlan, IsolationError> {
        self.inner.plan(cell, workspace)
    }

    fn run_request<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        command: CommandSpec,
        marker: Marker,
        key: RunKey,
        outputs: RunOutputs,
    ) -> BoxFuture<'a, Result<IsolatedRequest, IsolationError>> {
        if self.agent.is_some() {
            // The real create, record and attach, through the fake client's `create`, `inspect`
            // and `start` answers.
            return self.inner.run_request(plan, command, marker, key, outputs);
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let made = SpawnRequest::builder()
            .argv(vec![
                self.docker.to_string_lossy().into_owned(),
                String::from("run"),
                key.to_string(),
            ])
            .env(vec![(String::from("PATH"), path)])
            .marker(marker)
            .run(key)
            .stdout(outputs.stdout)
            .stderr(outputs.stderr)
            .deadline(plan.expiry)
            .record_dir(plan.record_dir.clone())
            .build()
            .map(|request| IsolatedRequest::new(request, Arc::new(NoContainer)))
            .map_err(|error| IsolationError::Plan {
                detail: error.to_string(),
            });
        Box::pin(async move { made })
    }

    fn collect_exec<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        command: &'a CommandSpec,
    ) -> BoxFuture<'a, Result<candler_core::isolation::ExecOutput, IsolationError>> {
        if self.agent.is_some() {
            return self.inner.collect_exec(plan, command);
        }
        Box::pin(async {
            Err(IsolationError::Unavailable {
                detail: String::from("collect_exec"),
            })
        })
    }

    fn collect_and_destroy<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        workspace: &'a Workspace<'a>,
        exit: &'a Exit,
        key: &'a RunKey,
    ) -> BoxFuture<'a, Result<ContainerOutcome, IsolationError>> {
        if self.agent.is_some() {
            return self.inner.collect_and_destroy(plan, workspace, exit, key);
        }
        Box::pin(async { Ok(ContainerOutcome::default()) })
    }
}

/// What a container read of the env image answers: the packages the image holds, and the names
/// each read asked for.
#[derive(Default)]
pub struct FakeReads {
    /// The packages the fake image holds, by import name.
    pub held: PackageReadings,
    /// The names of each read, in order.
    pub asked: Mutex<Vec<Vec<String>>>,
}

/// The machine around a job: the fake client, the fake gateway, the fake placement.
pub struct FakeHost {
    /// The container read of the env image, when a test gives the image packages.
    reads: Option<Arc<FakeReads>>,
    docker: PathBuf,
    /// The agent the runs are, when a test gives them a container; the fake client's `run` otherwise.
    agent: Option<Arc<FakeAgent>>,
    /// The milliseconds the job's clock reads, when a test drives it; the wall clock otherwise.
    ticks: Option<Arc<AtomicU64>>,
}

impl JobHost for FakeHost {
    fn docker_cli(
        &self,
        supervisor: Arc<Supervisor>,
        record_dir: PathBuf,
    ) -> Result<DockerCli, DockerError> {
        Ok(DockerCli::with_binary(
            supervisor,
            self.docker.clone(),
            ClientEnv::from_process(),
            record_dir,
        ))
    }

    fn gateway<'a>(
        &'a self,
        _rt: &'a Runtime,
        _spec: &'a JobSpec,
        // TRAIT_OBJECT: the gateway is a fake, as the session takes it from the host
    ) -> BoxFuture<'a, Result<Arc<dyn Gateway>, OrchestrateError>> {
        Box::pin(async {
            // TRAIT_OBJECT: the session takes the gateway as a trait object
            let service: Arc<dyn Gateway> = Arc::new(FakeGateway);
            Ok(service)
        })
    }

    fn packages<'a>(
        &'a self,
        _rt: &'a Runtime,
        _image: &'a ImageRef,
        names: &'a [String],
    ) -> BoxFuture<'a, Option<PackageReadings>> {
        Box::pin(async move {
            let reads = self.reads.as_ref()?;
            reads
                .asked
                .lock()
                .expect("the log of reads")
                .push(names.to_vec()); // BORROW: the log owns the names
            Some(
                reads
                    .held
                    .iter()
                    .filter(|(name, _)| names.contains(name))
                    .map(|(name, reading)| (name.clone(), reading.clone())) // BORROW: the answer owns its readings
                    .collect(),
            )
        })
    }

    fn clock(&self) -> Clock {
        match &self.ticks {
            Some(ticks) => {
                let ticks = Arc::clone(ticks); // BORROW: the clock shares the counter the test advances
                Arc::new(move || Duration::from_millis(ticks.load(Ordering::SeqCst)))
            }
            None => wall_clock(),
        }
    }

    // TRAIT_OBJECT: the host hands the runs an isolation as a trait object
    fn isolation(&self, isolation: DockerIsolation) -> Arc<dyn Isolation> {
        let inner = match self.agent.as_ref().and_then(|agent| agent.sweeper.as_ref()) {
            Some(sweeper) => isolation.with_sweeper(Arc::clone(sweeper)), // BORROW: the isolation shares the sweeper
            None => isolation,
        };
        Arc::new(Placed {
            inner,
            docker: self.docker.clone(),
            agent: self.agent.clone(), // BORROW: the isolation shares the agent
        })
    }
}

/// The gateway variables of the quiet harness.
pub fn quiet_gateway() -> GatewayEnv {
    let names = [
        String::from("QUIET_GATEWAY_URL"),
        String::from("QUIET_GATEWAY_TOKEN"),
    ];
    GatewayEnv::new(names[0].clone(), names[1].clone(), names.to_vec()) // BORROW: the names are owned by the environment
}

/// A harness that describes one command and reads no output.
pub struct QuietDriver;

impl HarnessDriver for QuietDriver {
    fn config_check(
        &self,

        plan: &candler_harness::driver::Plan,
    ) -> Option<candler_harness::spec::CommandSpec> {
        let _ = plan;

        None
    }

    fn read_config_check(&self, output: &[u8]) -> candler_harness::spec::CheckVerdict {
        let _ = output;

        candler_harness::spec::CheckVerdict::Clean
    }

    fn workspace_instruction_file(&self) -> &'static str {
        "AGENTS.md"
    }
    /// The quiet harness lays out skills only: the instruction files have no layout.
    fn layout(
        &self,
        path: &candler_schemas::primitives::FieldPath,
    ) -> Option<candler_harness::driver::Target> {
        candler_harness::layout::HarnessLayout::new(
            "fake",
            ".claude/skills",
            "AGENTS.md",
            "AGENTS.md",
        )
        .target(path)
        .filter(|target| matches!(target, candler_harness::driver::Target::Dir { .. }))
    }

    fn base_image(&self) -> candler_harness::spec::BaseImage {
        candler_harness::spec::BaseImage::new("base", Vec::new())
    }

    fn detect(&self, _sample: &[u8]) -> Option<semver::Version> {
        None
    }

    fn id(&self) -> HarnessId {
        HarnessId::new("claude-code".parse().expect("a harness name"))
    }

    fn supported(&self) -> semver::VersionReq {
        semver::VersionReq::parse(">=2.1, <3").expect("a version requirement")
    }

    fn version_probe(&self) -> CommandSpec {
        CommandSpec::builder()
            .argv(vec![String::from("claude"), String::from("--version")])
            .build()
            .expect("a command")
    }

    fn parse_version(&self, _output: &[u8]) -> Result<semver::Version, DriverError> {
        Ok(semver::Version::new(2, 1, 0))
    }

    fn answer(&self, setting: AgentSetting) -> Answer {
        let refused: &[AgentSetting] = &[AgentSetting::SessionMode];
        if refused.contains(&setting) {
            Answer::Refused {
                reason: "test stand-in",
            }
        } else {
            Answer::Mapped {
                construct: "test stand-in",
            }
        }
    }

    fn fact(&self, fact: DriverFact) -> Answer {
        let held: &[DriverFact] = &[DriverFact::GracefulStop];
        if held.contains(&fact) {
            Answer::Mapped {
                construct: "test stand-in",
            }
        } else {
            Answer::Refused {
                reason: "test stand-in",
            }
        }
    }

    fn gateway(&self) -> Option<GatewayEnv> {
        Some(quiet_gateway())
    }

    fn plan(&self, _cell: &Cell<'_>, _workspace: &Workspace<'_>) -> Result<Plan, DriverError> {
        Ok(Plan::new(
            Prepared::default(),
            CommandSpec::builder()
                .argv(vec![String::from("agent")])
                .build()?,
        ))
    }

    fn stop(&self) -> StopSpec {
        StopSpec::new(None, StopSignal::Term, Duration::from_secs(5))
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn live_reader(&self) -> Option<Box<dyn TraceReader>> {
        None
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn offline_reader(
        &self,
        _stream: &StreamName,
        _servers: &[String],
    ) -> Option<Box<dyn TraceReader>> {
        None
    }

    fn classify_exit(&self, _exit: &ProcessExit, _sessions: &[Session]) -> EndedBy {
        EndedBy::Completed
    }

    fn collect(&self, _workspace: &Workspace<'_>, _observed: &Observed) -> Vec<CollectSpec> {
        Vec::new()
    }
}

/// The quiet harness with a live reader that reads Claude Code's stream-json, and an end of its
/// own: the exit classifies as completed and the observed end as an agent error, so the end a run
/// records says which of the two the core asked.
pub struct ObservingDriver(pub QuietDriver);

impl HarnessDriver for ObservingDriver {
    fn config_check(
        &self,
        plan: &candler_harness::driver::Plan,
    ) -> Option<candler_harness::spec::CommandSpec> {
        self.0.config_check(plan)
    }

    fn read_config_check(&self, output: &[u8]) -> candler_harness::spec::CheckVerdict {
        self.0.read_config_check(output)
    }

    fn workspace_instruction_file(&self) -> &'static str {
        self.0.workspace_instruction_file()
    }
    fn layout(
        &self,
        path: &candler_schemas::primitives::FieldPath,
    ) -> Option<candler_harness::driver::Target> {
        self.0.layout(path)
    }

    fn base_image(&self) -> candler_harness::spec::BaseImage {
        candler_harness::spec::BaseImage::new("base", Vec::new())
    }

    fn detect(&self, _sample: &[u8]) -> Option<semver::Version> {
        None
    }

    fn id(&self) -> HarnessId {
        self.0.id()
    }

    fn supported(&self) -> semver::VersionReq {
        self.0.supported()
    }

    fn version_probe(&self) -> CommandSpec {
        self.0.version_probe()
    }

    fn parse_version(&self, output: &[u8]) -> Result<semver::Version, DriverError> {
        self.0.parse_version(output)
    }

    fn answer(&self, setting: AgentSetting) -> Answer {
        self.0.answer(setting)
    }

    fn fact(&self, fact: DriverFact) -> Answer {
        self.0.fact(fact)
    }

    fn gateway(&self) -> Option<GatewayEnv> {
        self.0.gateway()
    }

    fn plan(&self, cell: &Cell<'_>, workspace: &Workspace<'_>) -> Result<Plan, DriverError> {
        self.0.plan(cell, workspace)
    }

    fn stop(&self) -> StopSpec {
        self.0.stop()
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn live_reader(&self) -> Option<Box<dyn TraceReader>> {
        Some(Box::new(
            candler_harness_claude_code::ClaudeCodeReader::new(),
        ))
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn offline_reader(
        &self,
        _stream: &StreamName,
        _servers: &[String],
    ) -> Option<Box<dyn TraceReader>> {
        None
    }

    fn classify_exit(&self, exit: &ProcessExit, sessions: &[Session]) -> EndedBy {
        self.0.classify_exit(exit, sessions)
    }

    fn classify_end(
        &self,
        _exit: &ProcessExit,
        _sessions: &[Session],
        _observed: &Observed,
    ) -> EndedBy {
        EndedBy::agent_error(None)
    }

    fn collect(&self, workspace: &Workspace<'_>, observed: &Observed) -> Vec<CollectSpec> {
        self.0.collect(workspace, observed)
    }
}

/// The world of one job: a store, a job directory, the fake client and its log.
pub struct Rig {
    /// Keeps the directory alive.
    pub dir: TempDir,
    /// The store the runs are written to.
    pub store: Store,
    /// The log the fake client appends one JSON array of argv per call to.
    pub log: PathBuf,
    /// The wrapper script that is the client the job runs.
    pub docker: PathBuf,
    /// The job's id.
    pub job: JobId,
}

/// Writes `text` to `path` as an executable script.
fn write_script(path: &Path, text: &str) {
    fs::write(path, text).expect("a script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}

impl Rig {
    /// A world whose fake `run` sleeps `delay_s` seconds before it exits; not at all when 0.
    pub fn new(delay_s: u32) -> Self {
        let (dir, store, _lock) = fresh_store();
        let canned = dir.path().join("canned");
        let bin = dir.path().join("bin");
        for sub in [&canned, &bin] {
            fs::create_dir_all(sub).expect("a directory");
        }
        if delay_s > 0 {
            fs::write(canned.join("run.delay"), delay_s.to_string()).expect("a delay");
        }
        let log = dir.path().join("fake.log");
        let docker = bin.join("docker");
        write_script(
            &docker,
            &format!(
                "#!/bin/sh\nexport FAKE_DOCKER_LOG='{}' FAKE_DOCKER_DIR='{}'\n\
                 if [ \"$1 $2\" = 'container rm' ] && [ -f \"$FAKE_DOCKER_DIR/container-rm.once\" ]; then\n\
                 rm -f \"$FAKE_DOCKER_DIR/container-rm.once\"; echo 'rm refused' >&2; exit 1; fi\n\
                 exec '{}' \"$@\"\n",
                log.display(),
                canned.display(),
                super::fake_docker().display()
            ),
        );
        let job = job_id(34);
        JobDir::create(
            store.layout(),
            job.clone(), // BORROW: the directory owns a copy of the id
            &job_record(&job, JobState::Running),
        )
        .expect("the job directory");
        Self {
            dir,
            store,
            log,
            docker,
            job,
        }
    }

    /// The host of the job over this world.
    pub fn host(&self) -> Arc<FakeHost> {
        Arc::new(FakeHost {
            reads: None,
            docker: self.docker.clone(),
            agent: None,
            ticks: None,
        })
    }

    /// The host of the job over this world, whose env image answers `reads`.
    #[must_use]
    pub fn host_reading(&self, reads: &Arc<FakeReads>) -> Arc<FakeHost> {
        Arc::new(FakeHost {
            reads: Some(Arc::clone(reads)), // BORROW: the host shares the log the test reads
            docker: self.docker.clone(),
            agent: None,
            ticks: None,
        })
    }

    /// The host of the job over this world, whose runs are `agent`.
    #[must_use]
    pub fn host_with_agent(&self, agent: FakeAgent) -> Arc<FakeHost> {
        let canned = self.canned();
        fs::write(canned.join("create.out"), agent.cid.as_str()).expect("a create answer");
        fs::write(canned.join("start.early"), &agent.stdout).expect("a start answer");
        match &agent.until {
            Until::Exit => {}
            Until::Release(name) => {
                let gate = canned.join(name);
                fs::write(
                    canned.join("start.release"),
                    gate.to_string_lossy().as_bytes(),
                )
                .expect("a release gate");
            }
        }
        Arc::new(FakeHost {
            reads: None,
            docker: self.docker.clone(),
            agent: Some(Arc::new(agent)),
            ticks: None,
        })
    }

    /// The directory of the fake client's canned answers.
    #[must_use]
    pub fn canned(&self) -> PathBuf {
        self.dir.path().join("canned")
    }

    /// Lets the agent that waits on [`Until::Release`] of `name` exit by itself.
    pub fn release(&self, name: &str) {
        fs::write(self.canned().join(name), "").expect("a release");
    }

    /// The host of the job over this world, whose clock reads `ticks` milliseconds from zero
    /// and moves only when the test stores a new value.
    pub fn host_on(&self, ticks: &Arc<AtomicU64>) -> Arc<FakeHost> {
        Arc::new(FakeHost {
            reads: None,
            docker: self.docker.clone(),
            agent: None,
            ticks: Some(Arc::clone(ticks)), // BORROW: the host shares the counter the test advances
        })
    }

    /// The runtime of the job: the real supervisor, the fake client for the read half of docker,
    /// and no isolation, no gateway and no cell until the job sets them.
    pub fn runtime(&self) -> Runtime {
        // TRAIT_OBJECT: the supervisor and the runs take their sink as a trait object
        self.runtime_with_sink(Arc::new(Silent))
    }

    /// The runtime of the job, whose supervisor and runs report to `sink`.
    // TRAIT_OBJECT: the supervisor and the runs take their sink as a trait object
    pub fn runtime_with_sink(&self, sink: Arc<dyn EventSink>) -> Runtime {
        let supervisor = Arc::new(Supervisor::new(Arc::clone(&sink)));
        let records = self.dir.path().join("records");
        fs::create_dir_all(&records).expect("a directory");
        let docker = DockerCli::with_binary(
            Arc::clone(&supervisor),
            self.docker.clone(),
            ClientEnv::from_process(),
            records,
        );
        let slots_dir = self.dir.path().join("slots");
        fs::create_dir_all(&slots_dir).expect("a directory");
        let pins = Arc::new(PinStore::new(Arc::clone(&supervisor)));
        Runtime {
            supervisor,
            store: self.store.clone(),
            sink,
            slots: Slots::open(&slots_dir, 4).expect("the slots"),
            docker: Arc::new(docker),
            isolation: None,
            gateway: None,
            job: self.job.clone(),
            driver: Arc::new(QuietDriver),
            pins,
            cells: BTreeMap::new(),
            eval_infra: EvalInfra::default(),
        }
    }

    /// How many `run` calls the fake client logged.
    pub fn runs_logged(&self) -> usize {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Vec<String>>(line).ok())
            .filter(|argv| argv.first().is_some_and(|verb| verb == "run"))
            .count()
    }
}

/// A git repository that holds the skill `htn` in one commit, and that commit. The repository is
/// the same for every process of the run, so racing processes agree on the commit; it lies in the
/// build's scratch directory. A CI cache restores that directory as empty folders (rust-cache keeps
/// directories but deletes every file outside the build profiles); such a skeleton is rebuilt, and
/// git never searches above the scratch directory, so a missing repository fails here instead of
/// reading the checkout's own.
pub fn skill_repo() -> &'static (PathBuf, String) {
    static REPO: OnceLock<(PathBuf, String)> = OnceLock::new();
    REPO.get_or_init(|| {
        let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let root = scratch.join("job_skill_repo");
        let own = root.with_extension(std::process::id().to_string());
        let git = |dir: &Path, args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(["-c", "commit.gpgsign=false", "-C"])
                .arg(dir)
                .args(args)
                .env("GIT_CEILING_DIRECTORIES", scratch)
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
                .output()
                .expect("git runs");
            assert!(out.status.success(), "git {args:?} failed");
            String::from_utf8(out.stdout).expect("git prints text")
        };
        if !root.join(".git/HEAD").is_file() {
            // A skeleton left by a CI cache would make the rename below fail. Pruning removes
            // directories only, so it never harms a repository another process just placed.
            prune_empty_dirs(&root);
            let _ = fs::remove_dir_all(&own);
            fs::create_dir_all(own.join(".claude/skills/htn")).expect("the skill directory");
            fs::write(own.join(".claude/skills/htn/SKILL.md"), "skill\n").expect("the skill");
            git(&own, &["init", "-q"]);
            git(&own, &["add", "."]);
            git(&own, &["commit", "-q", "-m", "skill"]);
            if fs::rename(&own, &root).is_err() {
                // Another process won the race, and its repository is the same one.
                let _ = fs::remove_dir_all(&own);
            }
        }
        let commit = git(&root, &["rev-parse", "HEAD"]).trim().to_owned(); // BORROW: .to_owned() makes the owned text
        (root, commit)
    })
}

/// Removes every empty directory under `dir`, `dir` included, deepest first. A directory that
/// holds a file stays, so a repository survives with at most its empty folders gone.
fn prune_empty_dirs(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                prune_empty_dirs(&entry.path());
            }
        }
    }
    let _ = fs::remove_dir(dir);
}

/// The spec of a job over the experiment of `models` and the facts `facts`, under `wall_s`
/// seconds of job wall clock and `parallel` runs at once.
pub fn spec(models: &[&str], facts: &Facts, wall_s: u32, parallel: u32) -> JobSpec {
    let experiment: ExperimentFile = super::run_plan::experiment(models, 1);
    let mut resolved = serde_json::to_value(resolution(facts)).expect("resolution JSON");
    resolved["settings"] = json!([
        {"path": "model.token_secret", "value": "TEST_SECRET"},
    ]);
    // Provenance: a resolution holds a source for each value and each setting it resolved, here
    // the experiment file; a factor path, which the cells set, has none.
    resolved["sources"] = json!(
        [
            "budget.per_run.wall_s",
            "harness",
            "inputs",
            "isolation.image",
            "model.token_secret",
        ]
        .map(|path| json!({"path": path, "source": {"kind": "experiment_file"}}))
    );
    let budget: Budget = serde_json::from_value(json!({
        "per_run": {"wall_s": 3600},
        "wall_s": wall_s,
        "max_parallel": parallel,
    }))
    .expect("a budget");
    JobSpec {
        experiment,
        resolutions: vec![candler_core::runner::references::Resolved {
            tuple: Vec::new(),
            resolution: serde_json::from_value(resolved).expect("a resolution"),
        }],
        plans: Vec::new(),
        budget,
        force: false,
        inputs: Vec::new(),
        evaluation_inputs: Vec::new(),
    }
}

/// The host of a job whose isolation is wrapped by a [`ProbingIsolation`] the test reads: each
/// probed or executed command is answered from the scripts, and nothing else is changed.
pub struct Probed {
    inner: Arc<FakeHost>,
    /// What a probed command that starts with the program is answered with.
    pub answers: Vec<(String, StartProbe)>,
    /// The programs a probe sees exit unless standard input is held open.
    pub eof_exits: Vec<String>,
    /// The programs a probe sees exit unless the file exists under a mount.
    pub needs: Vec<String>,
    /// What a command run for its output prints, by program.
    pub prints: Vec<(String, String)>,
    /// How a command run for its output ends, by program, where it prints more than text.
    pub ran: Vec<(String, candler_core::isolation::ExecOutput)>,
    probing: Mutex<Option<Arc<ProbingIsolation>>>,
}

impl Probed {
    /// A host over `inner` that scripts nothing.
    pub fn new(inner: Arc<FakeHost>) -> Self {
        Self {
            inner,
            answers: Vec::new(),
            eof_exits: Vec::new(),
            needs: Vec::new(),
            prints: Vec::new(),
            ran: Vec::new(),
            probing: Mutex::new(None),
        }
    }

    /// The isolation the job built.
    pub fn probing(&self) -> Arc<ProbingIsolation> {
        self.probing
            .lock()
            .expect("the double")
            .clone() // BORROW: the test reads the same double
            .expect("the job built an isolation")
    }
}

impl JobHost for Probed {
    fn docker_cli(
        &self,
        supervisor: Arc<Supervisor>,
        record_dir: PathBuf,
    ) -> Result<DockerCli, DockerError> {
        self.inner.docker_cli(supervisor, record_dir)
    }

    fn gateway<'a>(
        &'a self,
        rt: &'a Runtime,
        spec: &'a JobSpec,
    ) -> BoxFuture<'a, Result<Arc<dyn Gateway>, OrchestrateError>> {
        self.inner.gateway(rt, spec)
    }

    fn isolation(&self, isolation: DockerIsolation) -> Arc<dyn Isolation> {
        let probing = Arc::new(ProbingIsolation::new(self.inner.isolation(isolation)));
        for (program, answer) in &self.answers {
            probing.answer(program, answer.clone()); // BORROW: the double owns its answers
        }
        for program in &self.needs {
            probing.needs_file(program);
        }
        for program in &self.eof_exits {
            probing.exit_at_eof(program, "stdin closed");
        }
        for (program, output) in &self.prints {
            probing.print(program, output);
        }
        for (program, output) in &self.ran {
            probing.ran(program, output.clone()); // BORROW: the double owns its answers
        }
        *self.probing.lock().expect("the double") = Some(Arc::clone(&probing)); // BORROW: the test reads the same double
        probing
    }
}

/// Runs `job` under `rt` on `host` to its end.
pub fn run_to_end(rt: Runtime, job: JobSpec, host: Arc<dyn JobHost>) -> JobOutcome {
    let (cancel, _keep) = watch::channel::<Option<JobCause>>(None);
    let ctl = JobControl {
        cancel: Arc::new(cancel),
    };
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(orchestrate_with(rt, job, ctl, host))
}
