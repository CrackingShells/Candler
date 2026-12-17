//! Fakes of the docker seams for tests: a recording [`DockerDriver`] with hand-written answers, a
//! recording [`DestroyDriver`], the [`AllowlistDriver`] that panics on an id it was not told
//! about, and a [`FakeJobView`].
//!
//! A fake never starts a process and never reaches docker. The one exception is
//! [`CleanupDestroyer`], the destroy half of a test that only removes what it created.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use candler_schemas::primitives::{ContainerId, JobId};
use futures::future::BoxFuture;

use candler_core::isolation::docker::DockerError;
use candler_core::isolation::driver::{DestroyDriver, DockerDriver};
use candler_core::isolation::model::{
    BuildRequest, ContainerRef, ImageInfo, Inspect, LabelSel, Labels, NetworkInfo, NetworkName,
};
use candler_core::jobs::view::{ChildEntry, JobView, JobViewError};

/// A capture answer: the needle of the call it answers and what it gives.
type Canned = (String, Result<Vec<u8>, DockerError>);

/// Locks `mutex`, going on with the data of a holder that panicked.
fn held<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A [`DockerDriver`] that answers from what a test wrote and records every call as a line.
#[derive(Debug, Default)]
pub struct RecordingDocker {
    calls: Mutex<Vec<String>>,
    inspects: Mutex<BTreeMap<String, Inspect>>,
    listed: Mutex<Vec<ContainerRef>>,
    images: Mutex<BTreeMap<String, ImageInfo>>,
    captures: Mutex<Vec<Canned>>,
    created: Mutex<VecDeque<Result<ContainerId, DockerError>>>,
    attach_refused: std::sync::atomic::AtomicBool,
}

impl RecordingDocker {
    /// A fake that knows nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers `inspect(id)` with `answer`.
    #[must_use]
    pub fn with_inspect(self, id: &str, answer: Inspect) -> Self {
        held(&self.inspects).insert(id.to_owned(), answer);
        self
    }

    /// Answers every `ps_by_label` with `containers`.
    #[must_use]
    pub fn with_listed(self, containers: Vec<ContainerRef>) -> Self {
        *held(&self.listed) = containers;
        self
    }

    /// Answers `image_inspect(reference)` with `info`, and a `build` whose tag is `reference`.
    #[must_use]
    pub fn with_image(self, reference: &str, info: ImageInfo) -> Self {
        held(&self.images).insert(reference.to_owned(), info);
        self
    }

    /// Answers a `capture` whose arguments, joined by spaces, contain `needle` with `answer`. The
    /// first rule that matches answers; a capture that matches none fails.
    #[must_use]
    pub fn with_capture(self, needle: &str, answer: Result<Vec<u8>, DockerError>) -> Self {
        held(&self.captures).push((needle.to_owned(), answer)); // BORROW: the rule owns its needle
        self
    }

    /// Refuses the request that attaches to a created container, as a client that cannot be
    /// built does.
    #[must_use]
    pub fn with_attach_refused(self) -> Self {
        self.attach_refused
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self
    }

    /// Answers the next `create` with `answer`; the answers are given in the order queued, and a
    /// `create` after the last fails.
    #[must_use]
    pub fn with_created(self, answer: Result<ContainerId, DockerError>) -> Self {
        held(&self.created).push_back(answer);
        self
    }

    /// The calls so far, one line each, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        held(&self.calls).clone()
    }

    fn record(&self, line: String) {
        held(&self.calls).push(line);
    }
}

impl DockerDriver for RecordingDocker {
    fn attach(
        &self,
        run: candler_core::isolation::docker::AttachedRun,
    ) -> Result<candler_core::supervise::spawn::SpawnRequest, candler_core::supervise::SuperviseError>
    {
        if self
            .attach_refused
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(candler_core::supervise::SuperviseError::InvalidRequest {
                detail: String::from("the client request is refused"),
            });
        }
        candler_core::isolation::docker::attached_request(run)
    }

    fn inspect<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<Inspect, DockerError>> {
        self.record(format!("inspect {id}"));
        let answer = held(&self.inspects).get(id).cloned();
        Box::pin(async move {
            answer.ok_or_else(|| DockerError::Failed {
                detail: format!("no such container: {id}"),
            })
        })
    }

    fn inspect_many<'a>(
        &'a self,
        ids: &'a [String],
    ) -> BoxFuture<'a, Vec<Result<Inspect, DockerError>>> {
        self.record(format!("inspect_many {}", ids.join(" ")));
        let known = held(&self.inspects);
        let answers: Vec<Result<Inspect, DockerError>> = ids
            .iter()
            .map(|id| {
                known
                    .get(id.as_str())
                    .cloned()
                    .ok_or_else(|| DockerError::NotFound {
                        detail: format!("No such container: {id}"),
                    })
            })
            .collect();
        drop(known);
        Box::pin(async move { answers })
    }

    fn create(&self, args: Vec<String>) -> BoxFuture<'_, Result<ContainerId, DockerError>> {
        self.record(format!("create {}", args.join(" ")));
        let answer = held(&self.created).pop_front().unwrap_or_else(|| {
            Err(DockerError::Failed {
                detail: format!("no scripted answer for create: {}", args.join(" ")),
            })
        });
        Box::pin(async move { answer })
    }

    fn ps_by_label<'a>(
        &'a self,
        sel: &'a LabelSel,
    ) -> BoxFuture<'a, Result<Vec<ContainerRef>, DockerError>> {
        self.record(format!("ps {}={}", sel.key, sel.value));
        let listed = held(&self.listed).clone();
        Box::pin(async move { Ok(listed) })
    }

    fn network_create<'a>(
        &'a self,
        name: &'a NetworkName,
        internal: bool,
        labels: &'a Labels,
    ) -> BoxFuture<'a, Result<(), DockerError>> {
        let _ = labels;
        self.record(format!(
            "network create {} internal={internal}",
            name.as_str()
        ));
        Box::pin(async { Ok(()) })
    }

    fn network_inspect<'a>(
        &'a self,
        name: &'a NetworkName,
    ) -> BoxFuture<'a, Result<NetworkInfo, DockerError>> {
        self.record(format!("network inspect {}", name.as_str()));
        Box::pin(async {
            Err(DockerError::Failed {
                detail: "no such network".to_owned(),
            })
        })
    }

    fn image_inspect<'a>(
        &'a self,
        reference: &'a str,
    ) -> BoxFuture<'a, Result<Option<ImageInfo>, DockerError>> {
        self.record(format!("image inspect {reference}"));
        let info = held(&self.images).get(reference).cloned();
        Box::pin(async move { Ok(info) })
    }

    fn capture(
        &self,
        args: Vec<String>,
        deadline: std::time::Duration,
    ) -> BoxFuture<'_, Result<Vec<u8>, DockerError>> {
        let line = args.join(" ");
        self.record(format!("capture {line}"));
        let _ = deadline;
        let answer = held(&self.captures)
            .iter()
            .find(|(needle, _)| line.contains(needle.as_str())) // BORROW: explicit .as_str()
            .map(|(_, answer)| answer.clone()); // BORROW: .clone() gives the call its own answer
        Box::pin(async move {
            answer.unwrap_or_else(|| {
                Err(DockerError::Failed {
                    detail: format!("no scripted answer for: {line}"),
                })
            })
        })
    }

    fn build<'a>(
        &'a self,
        request: &'a BuildRequest,
    ) -> BoxFuture<'a, Result<ImageInfo, DockerError>> {
        self.record(format!(
            "build {} {}",
            request.tag,
            request.context.display()
        ));
        let built = held(&self.images).get(&request.tag).cloned();
        Box::pin(async move {
            built.ok_or_else(|| DockerError::Unavailable {
                detail: "RecordingDocker::build has no image scripted for this tag".to_owned(),
            })
        })
    }
}

/// A [`DestroyDriver`] that destroys nothing and records every call as a line.
#[derive(Debug, Default)]
pub struct RecordingDestroyer {
    calls: Mutex<Vec<String>>,
}

impl RecordingDestroyer {
    /// A destroyer with no calls.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The calls so far, one line each, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        held(&self.calls).clone()
    }
}

impl DestroyDriver for RecordingDestroyer {
    fn stop<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        held(&self.calls).push(format!("stop {id}"));
        Box::pin(async { Ok(()) })
    }

    fn rm<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        held(&self.calls).push(format!("rm {id}"));
        Box::pin(async { Ok(()) })
    }

    fn network_rm<'a>(&'a self, name: &'a NetworkName) -> BoxFuture<'a, Result<(), DockerError>> {
        held(&self.calls).push(format!("network rm {}", name.as_str()));
        Box::pin(async { Ok(()) })
    }
}

/// Wraps a driver and panics when asked to destroy a container or a network it was not told
/// about. A test allows the ids it created; a destroy of any other id is a bug in the code under
/// test, and a panic cannot be swallowed as an error.
#[derive(Debug)]
pub struct AllowlistDriver<D> {
    inner: D,
    containers: Mutex<BTreeSet<String>>,
    networks: Mutex<BTreeSet<String>>,
}

impl<D> AllowlistDriver<D> {
    /// A wrapper around `inner` that allows nothing yet.
    #[must_use]
    pub fn new(inner: D) -> Self {
        Self {
            inner,
            containers: Mutex::new(BTreeSet::new()),
            networks: Mutex::new(BTreeSet::new()),
        }
    }

    /// Allows destroying the container `id`.
    pub fn allow_container(&self, id: &str) {
        held(&self.containers).insert(id.to_owned());
    }

    /// Allows removing the network `name`.
    pub fn allow_network(&self, name: &str) {
        held(&self.networks).insert(name.to_owned());
    }

    /// The wrapped driver.
    #[must_use]
    pub const fn inner(&self) -> &D {
        &self.inner
    }

    fn check_container(&self, verb: &str, id: &str) {
        assert!(
            held(&self.containers).contains(id),
            "{verb} of the container `{id}`, which the test did not create"
        );
    }
}

impl<D: DockerDriver> DockerDriver for AllowlistDriver<D> {
    fn inspect<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<Inspect, DockerError>> {
        self.inner.inspect(id)
    }

    fn inspect_many<'a>(
        &'a self,
        ids: &'a [String],
    ) -> BoxFuture<'a, Vec<Result<Inspect, DockerError>>> {
        self.inner.inspect_many(ids)
    }

    fn create(&self, args: Vec<String>) -> BoxFuture<'_, Result<ContainerId, DockerError>> {
        Box::pin(async move {
            let created = self.inner.create(args).await?;
            self.allow_container(created.as_str());
            Ok(created)
        })
    }

    fn ps_by_label<'a>(
        &'a self,
        sel: &'a LabelSel,
    ) -> BoxFuture<'a, Result<Vec<ContainerRef>, DockerError>> {
        self.inner.ps_by_label(sel)
    }

    fn network_create<'a>(
        &'a self,
        name: &'a NetworkName,
        internal: bool,
        labels: &'a Labels,
    ) -> BoxFuture<'a, Result<(), DockerError>> {
        self.allow_network(name.as_str());
        self.inner.network_create(name, internal, labels)
    }

    fn network_inspect<'a>(
        &'a self,
        name: &'a NetworkName,
    ) -> BoxFuture<'a, Result<NetworkInfo, DockerError>> {
        self.inner.network_inspect(name)
    }

    fn image_inspect<'a>(
        &'a self,
        reference: &'a str,
    ) -> BoxFuture<'a, Result<Option<ImageInfo>, DockerError>> {
        self.inner.image_inspect(reference)
    }

    fn build<'a>(
        &'a self,
        request: &'a BuildRequest,
    ) -> BoxFuture<'a, Result<ImageInfo, DockerError>> {
        self.inner.build(request)
    }

    fn capture(
        &self,
        args: Vec<String>,
        deadline: std::time::Duration,
    ) -> BoxFuture<'_, Result<Vec<u8>, DockerError>> {
        self.inner.capture(args, deadline)
    }

    fn capture_exec(
        &self,
        args: Vec<String>,
        deadline: std::time::Duration,
    ) -> BoxFuture<'_, Result<candler_core::isolation::docker::ExecOutput, DockerError>> {
        self.inner.capture_exec(args, deadline)
    }
}

impl<D: DestroyDriver> DestroyDriver for AllowlistDriver<D> {
    fn stop<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        self.check_container("stop", id);
        self.inner.stop(id)
    }

    fn rm<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        self.check_container("rm", id);
        self.inner.rm(id)
    }

    fn network_rm<'a>(&'a self, name: &'a NetworkName) -> BoxFuture<'a, Result<(), DockerError>> {
        assert!(
            held(&self.networks).contains(name.as_str()),
            "network rm of `{}`, which the test did not create",
            name.as_str()
        );
        self.inner.network_rm(name)
    }
}

/// A [`JobView`] that answers from what a test wrote.
#[derive(Debug, Clone)]
pub struct FakeJobView {
    job: JobId,
    children: Vec<ChildEntry>,
    lost: Vec<JobId>,
}

impl FakeJobView {
    /// A view of `job` with no records and no lost job.
    #[must_use]
    pub const fn new(job: JobId) -> Self {
        Self {
            job,
            children: Vec::new(),
            lost: Vec::new(),
        }
    }

    /// The records the view returns.
    #[must_use]
    pub fn with_children(mut self, children: Vec<ChildEntry>) -> Self {
        self.children = children;
        self
    }

    /// The jobs the view calls lost.
    #[must_use]
    pub fn with_lost(mut self, lost: Vec<JobId>) -> Self {
        self.lost = lost;
        self
    }

    /// The view as the guard holds it.
    #[must_use]
    pub fn shared(self) -> Arc<dyn JobView> {
        // TRAIT_OBJECT: the guard holds the view as a trait object
        Arc::new(self)
    }
}

impl JobView for FakeJobView {
    fn job<'a>(&'a self) -> &'a JobId {
        &self.job
    }

    fn children(&self) -> Result<Vec<ChildEntry>, JobViewError> {
        Ok(self.children.clone())
    }

    fn is_lost(&self, job: &JobId) -> Result<bool, JobViewError> {
        Ok(self.lost.contains(job))
    }
}

/// An [`Isolation`](candler_core::isolation::Isolation) that answers a start probe from a script
/// and passes everything else to the isolation it wraps. It records each probed command, each
/// command run for its output, and each run request with the mounts of its container.
pub struct ProbingIsolation {
    // TRAIT_OBJECT: the wrapped isolation is the job's own, or a fake
    inner: Arc<dyn candler_core::isolation::Isolation>,
    answers: Mutex<BTreeMap<String, candler_core::isolation::StartProbe>>,
    probed: Mutex<Vec<Vec<String>>>,
    runs: Mutex<usize>,
    eof_exits: Mutex<BTreeMap<String, String>>,
    needs: Mutex<BTreeSet<String>>,
    prints: Mutex<BTreeMap<String, candler_core::isolation::docker::ExecOutput>>,
    executed: Mutex<
        Vec<(
            Vec<String>,
            Vec<candler_core::isolation::container::mounts::MountSpec>,
        )>,
    >,
    executed_env: Mutex<Vec<Vec<(String, String)>>>,
    run_mounts: Mutex<Vec<Vec<candler_core::isolation::container::mounts::MountSpec>>>,
}

impl ProbingIsolation {
    /// A probing isolation over `inner`. A command no answer names is running.
    #[must_use]
    pub fn new(inner: Arc<dyn candler_core::isolation::Isolation>) -> Self {
        // BORROW: the wrapper shares the isolation it wraps
        Self {
            inner,
            answers: Mutex::new(BTreeMap::new()),
            probed: Mutex::new(Vec::new()),
            runs: Mutex::new(0),
            eof_exits: Mutex::new(BTreeMap::new()),
            needs: Mutex::new(BTreeSet::new()),
            prints: Mutex::new(BTreeMap::new()),
            executed: Mutex::new(Vec::new()),
            executed_env: Mutex::new(Vec::new()),
            run_mounts: Mutex::new(Vec::new()),
        }
    }

    /// Makes a command run for its output whose program is `program` print `output`; one no
    /// answer names prints nothing.
    pub fn print(&self, program: &str, output: &str) {
        held(&self.prints).insert(
            program.to_owned(), // BORROW: the script owns its words
            candler_core::isolation::docker::ExecOutput::printed(output.as_bytes().to_vec()),
        );
    }

    /// Makes a command run for its output whose program is `program` end as `output` says.
    pub fn ran(&self, program: &str, output: candler_core::isolation::docker::ExecOutput) {
        held(&self.prints).insert(program.to_owned(), output); // BORROW: the script owns its words
    }

    /// The environment of the container of each command run for its output so far.
    #[must_use]
    pub fn executed_env(&self) -> Vec<Vec<(String, String)>> {
        held(&self.executed_env).clone() // BORROW: the caller owns the copy
    }

    /// The commands run for their output so far, as their words, each with the mounts of the
    /// container it ran in.
    #[must_use]
    pub fn executed(
        &self,
    ) -> Vec<(
        Vec<String>,
        Vec<candler_core::isolation::container::mounts::MountSpec>,
    )> {
        held(&self.executed).clone() // BORROW: the caller reads its own copy
    }

    /// The mounts of the container of each run request, in order.
    #[must_use]
    pub fn run_mounts(&self) -> Vec<Vec<candler_core::isolation::container::mounts::MountSpec>> {
        held(&self.run_mounts).clone() // BORROW: the caller reads its own copy
    }

    /// Answers a probe whose command starts with the program `program` with `answer`.
    pub fn answer(&self, program: &str, answer: candler_core::isolation::StartProbe) {
        held(&self.answers).insert(program.to_owned(), answer);
    }

    /// Makes a probed command whose program is `program` exit with `output` when its container
    /// does not hold standard input open, as a server that stops at end of input does.
    pub fn exit_at_eof(&self, program: &str, output: &str) {
        held(&self.eof_exits).insert(program.to_owned(), output.to_owned());
    }

    /// Makes a probed command whose program is `program`, a path relative to a mount, exit unless
    /// that file exists under the source of one of the plan's mounts.
    pub fn needs_file(&self, program: &str) {
        held(&self.needs).insert(program.to_owned());
    }

    /// The commands probed so far, as their words.
    #[must_use]
    pub fn probed(&self) -> Vec<Vec<String>> {
        held(&self.probed).clone() // BORROW: the caller reads its own copy
    }

    /// How many run requests were made.
    #[must_use]
    pub fn runs(&self) -> usize {
        *held(&self.runs)
    }
}

impl candler_core::isolation::Isolation for ProbingIsolation {
    fn plan(
        &self,
        cell: &candler_harness::spec::Cell<'_>,
        workspace: &candler_harness::spec::Workspace<'_>,
    ) -> Result<
        candler_core::isolation::model::ContainerPlan,
        candler_core::isolation::IsolationError,
    > {
        self.inner.plan(cell, workspace)
    }

    fn run_request<'a>(
        &'a self,
        plan: &'a candler_core::isolation::model::ContainerPlan,
        command: candler_harness::spec::CommandSpec,
        marker: candler_schemas::primitives::Marker,
        key: candler_schemas::primitives::RunKey,
        outputs: candler_core::isolation::RunOutputs,
    ) -> BoxFuture<
        'a,
        Result<candler_core::isolation::IsolatedRequest, candler_core::isolation::IsolationError>,
    > {
        *held(&self.runs) += 1;
        held(&self.run_mounts).push(plan.mounts.clone()); // BORROW: the log owns the mounts
        self.inner.run_request(plan, command, marker, key, outputs)
    }

    fn collect_exec<'a>(
        &'a self,
        plan: &'a candler_core::isolation::model::ContainerPlan,
        command: &'a candler_harness::spec::CommandSpec,
    ) -> BoxFuture<
        'a,
        Result<
            candler_core::isolation::docker::ExecOutput,
            candler_core::isolation::IsolationError,
        >,
    > {
        held(&self.executed).push((command.argv().to_vec(), plan.mounts.clone())); // BORROW: the log owns the words and the mounts
        held(&self.executed_env).push(plan.env.clone()); // BORROW: the log owns the environment
        let printed = command
            .argv()
            .first()
            .and_then(|program| held(&self.prints).get(program).cloned()) // BORROW: the caller owns the output
            .unwrap_or_else(|| candler_core::isolation::docker::ExecOutput::printed(Vec::new()));
        Box::pin(async move { Ok(printed) })
    }

    fn collect_and_destroy<'a>(
        &'a self,
        plan: &'a candler_core::isolation::model::ContainerPlan,
        workspace: &'a candler_harness::spec::Workspace<'a>,
        exit: &'a candler_core::supervise::stop::Exit,
        key: &'a candler_schemas::primitives::RunKey,
    ) -> BoxFuture<
        'a,
        Result<
            candler_core::isolation::model::ContainerOutcome,
            candler_core::isolation::IsolationError,
        >,
    > {
        self.inner.collect_and_destroy(plan, workspace, exit, key)
    }

    fn start_probe<'a>(
        &'a self,
        plan: &'a candler_core::isolation::model::ContainerPlan,
        command: &'a candler_harness::spec::CommandSpec,
        _key: candler_schemas::primitives::RunKey,
        _wait: std::time::Duration,
    ) -> BoxFuture<
        'a,
        Result<candler_core::isolation::StartProbe, candler_core::isolation::IsolationError>,
    > {
        held(&self.probed).push(command.argv().to_vec()); // BORROW: the log owns the words
        let program = command.argv().first();
        let missing = program
            .filter(|program| held(&self.needs).contains(program.as_str()))
            .filter(|program| {
                !plan
                    .mounts
                    .iter()
                    .any(|mount| mount.source.join(program.as_str()).is_file())
            })
            .map(|_| candler_core::isolation::StartProbe::Exited {
                output: String::from("no such file"),
            });
        let at_eof = program
            .filter(|_| !plan.interactive)
            .and_then(|program| held(&self.eof_exits).get(program).cloned()) // BORROW: the caller owns the output
            .map(|output| candler_core::isolation::StartProbe::Exited { output });
        let answer = missing
            .or(at_eof)
            .or_else(|| {
                program.and_then(|program| held(&self.answers).get(program).cloned()) // BORROW: the caller owns the answer
            })
            .unwrap_or(candler_core::isolation::StartProbe::Running);
        Box::pin(async move { Ok(answer) })
    }
}

/// The destroy half of a test that only cleans up what it created: `docker` runs as a real
/// process for each verb, with no Candler code between. Wrap it in an [`AllowlistDriver`] so that
/// it removes only the ids the test made. A guard that exercises Candler's own destroy goes
/// through `ContainerGuard::over_docker` instead.
#[derive(Debug, Default, Clone, Copy)]
pub struct CleanupDestroyer;

/// Runs `docker args…` and turns a failure into the error a driver reports.
fn docker(args: &[&str]) -> Result<(), DockerError> {
    let output = Command::new("docker")
        .args(args)
        .output()
        .map_err(|error| DockerError::Failed {
            detail: error.to_string(),
        })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(DockerError::Failed {
            detail: String::from_utf8_lossy(&output.stderr).trim().to_owned(), // BORROW: .to_owned() gives the error its own text
        })
    }
}

impl DestroyDriver for CleanupDestroyer {
    fn stop<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        Box::pin(async move { docker(&["container", "stop", "--time", "1", id]) })
    }

    fn rm<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), DockerError>> {
        Box::pin(async move { docker(&["container", "rm", "--force", id]) })
    }

    fn network_rm<'a>(&'a self, name: &'a NetworkName) -> BoxFuture<'a, Result<(), DockerError>> {
        // BORROW: .as_str() names the network
        Box::pin(async move { docker(&["network", "rm", name.as_str()]) })
    }
}
