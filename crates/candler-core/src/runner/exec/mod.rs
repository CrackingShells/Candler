//! Executing one run: spawning its container, ending it, collecting its files and sealing it.

pub mod cell;
pub mod collect;
pub mod ends;
pub mod gather;
pub mod seal;
pub mod session;
pub mod spawn;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;

use crate::frames::RawFileInfo;
use candler_harness::driver::{HarnessDriver, Plan, Target};
use candler_harness::spec::{
    Cell, CommandSpec, FileRoot, Framing, GATEWAY_STREAM, Observed, PreparedFile, ProcessExit,
    RunTotals, StateKind, Workspace,
};
use candler_schemas::container::ContainerRole;
use candler_schemas::execution::{
    Comparable, EventPayload, Integrity, InvalidReason, ReferencePin, RunManifest, RunTree,
};
use candler_schemas::primitives::{ContainerId, Digest, Marker, RelPath, RunKey};
use candler_schemas::process::ExitStatus;
use candler_schemas::raw::{RawRef, StreamName};
use candler_schemas::trace::{RawFileRef, TraceFile, TraceHeader};
use candler_schemas::values::ValueSource;
use futures::future::BoxFuture;
use tokio::sync::watch;

pub(crate) use self::cell::CellRun;
pub(crate) use self::cell::ExecError;
use self::collect::finish_attempt;
use self::ends::{EndInput, TraceFacts, classify_end};
use self::gather::{
    collect_commands, collect_home, collect_outputs, read_stream, resolved_record, spent,
    store_stream, with_context_start,
};
use self::seal::{RawStreamFile, seal_run};
use self::session::{SessionHandle, SessionRun, monotonic_clock, session_config};
use self::spawn::{Started, live_observer_with, require_isolation, start_attempt};
use super::evidence::census::{census, census_instructions};
use super::evidence::leak::input_leak;
use super::evidence::provenance::provenance_values;
use super::evidence::run::{RunFacts, run_values};
use super::evidence::session::{control_values, session_values};
use super::evidence::tree::tree_json;
use super::evidence::{Evidence, InputDigest, Inputs};
use super::plan::RunPlan;
use super::references::extraction_of;
use super::{RunControl, RunOutcome, RunStatus, Runtime};
use crate::isolation::container::agent_home;
use crate::isolation::container::mounts::{MountMode, MountRoots, MountSpec, mounts};
use crate::isolation::gateway::{census_context, census_init};
use crate::isolation::layout;
use crate::isolation::model::ContainerPlan;
use crate::isolation::{Isolation, IsolationError, RunOutputs};
use crate::jobs::model::JobCause;
use crate::jobs::slots::Slot;
use crate::resolve::reference::references_in;
use crate::resolve::reference::skip_git;
use crate::store::blob::digest_of_file;
use crate::store::layout::stream_of_raw_file;
use crate::store::run::{Existing, RunWriter};
use crate::store::{Store, StoreError};
use crate::supervise::SuperviseError;
use crate::supervise::git::mark_executable;
use crate::supervise::now;
use crate::supervise::spawn::OutputSpec;
use crate::supervise::stop::{Ended, Exit};
use crate::tree::BuildContext;

/// Executes the run `plan` while holding `slot`.
///
/// One attempt runs and is sealed. A gateway failure on a first attempt comes back with
/// [`ends::Retry::Once`]: the caller opens the next attempt with `Store::next_attempt` and calls
/// again. An error means no run directory was made, or the run is left unsealed for
/// `Store::seal_interrupted`; it never means a deleted run.
///
/// # Errors
/// [`ExecError::Isolation`] when the runtime has no isolation or the run cannot be placed,
/// [`ExecError::Store`] when the run cannot be written, [`ExecError::Manifest`] when its manifest
/// cannot be built, [`ExecError::Driver`] when the harness
/// cannot describe the run and [`ExecError::Supervise`] when the child cannot be run.
pub(crate) fn exec_run<'a>(
    rt: &'a Runtime,
    plan: &'a RunPlan,
    slot: &'a Slot,
    ctl: &'a RunControl,
) -> BoxFuture<'a, Result<RunOutcome, ExecError>> {
    Box::pin(drive(rt, plan, slot, ctl))
}

/// An error of the run's own directory that no store call reports.
fn local(op: &str, error: &io::Error) -> IsolationError {
    IsolationError::Plan {
        detail: format!("{op}: {error}"),
    }
}

/// The stream named `name`.
fn stream(name: &str) -> Result<StreamName, IsolationError> {
    StreamName::from_str(name).map_err(|error| IsolationError::Plan {
        detail: error.to_string(), // BORROW: .to_string() gives owned text
    })
}

/// The manifest of a run in the state `integrity` says.
fn manifest_of(
    rt: &Runtime,
    plan: &RunPlan,
    cell: &CellRun,
    integrity: Integrity,
    measured: Vec<candler_schemas::values::MeasuredValue>,
    started_at: candler_schemas::primitives::Timestamp,
    ended_at: Option<candler_schemas::primitives::Timestamp>,
) -> Result<RunManifest, ExecError> {
    // BORROW: a stored comparable wins over the fresh one, so a forced run keeps its record
    let comparable = plan.stored.as_ref().unwrap_or(&cell.comparable).clone();
    let mut builder = RunManifest::builder()
        .run(plan.key.clone()) // BORROW: the manifest owns the key
        .experiment(cell.experiment.clone()) // BORROW: the manifest owns the digest
        .comparable(comparable)
        .integrity(integrity)
        .job(rt.job.clone()) // BORROW: the manifest owns the job id
        .started_at(started_at);
    for entry in &cell.treatment {
        builder = builder.treatment(entry.clone()); // BORROW: the manifest owns its treatment record
    }
    for source in &cell.sources {
        builder = builder.source(source.clone()); // BORROW: the manifest owns its sources
    }
    for secret in &cell.secrets {
        builder = builder.secret(secret.clone()); // BORROW: the manifest owns its secrets
    }
    for deviation in &plan.deviations {
        builder = builder.deviation(deviation.clone()); // BORROW: the manifest owns its deviations
    }
    for input in &cell.evaluation_inputs {
        builder = builder.evaluation_input(input.clone()); // BORROW: the manifest owns its evaluation inputs
    }
    for value in measured {
        builder = builder.measured(value);
    }
    if let Some(ended) = ended_at {
        builder = builder.ended_at(ended);
    }
    Ok(builder.build()?)
}

/// The files a cell's run starts with: the driver's plan for the cell, and its prepared files and
/// reference files written under `workspace_dir` and `home`, with the digest of each file by path.
/// It writes no run record.
///
/// # Errors
/// [`ExecError`] when the driver refuses the cell, a reference holds a path the driver renders,
/// a reference cannot be extracted or a file cannot be written.
pub(crate) async fn stage_cell(
    rt: &Runtime,
    cell: &CellRun,
    comparable: &candler_schemas::execution::Comparable,
    view: &Cell<'_>,
    workspace_dir: &Path,
    home: &Path,
) -> Result<(Plan, BTreeMap<String, Digest>), ExecError> {
    let plan = rt.driver.plan(view, &Workspace::new(workspace_dir))?;
    let prepared = &plan.prepared;
    let skills = reference_files(rt, cell, comparable).await?;
    let rendered: BTreeSet<&str> = prepared.files.iter().map(|f| f.path.as_str()).collect(); // BORROW: explicit .as_str()
    let mut written: BTreeMap<String, Digest> = BTreeMap::new();
    for file in &skills {
        if rendered.contains(file.path.as_str()) {
            // BORROW: the rendered set holds `&str`, so the path is lent as one
            return Err(IsolationError::Plan {
                detail: format!("a reference holds `{}`, which prepare renders", file.path),
            }
            .into());
        }
    }
    for file in skills.iter().chain(&prepared.files) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "a root this core does not know is the workspace, where the agent's tools work"
        )]
        let root = match file.root {
            FileRoot::Home => home,
            _ => workspace_dir,
        };
        let digest =
            write_file(root, file).map_err(|e| local("cannot write a workspace file", &e))?;
        written.insert(file.path.as_str().to_owned(), digest); // BORROW: the map owns its paths
    }
    Ok((plan, written))
}

/// The container of one cell: the isolation's plan, the harness's environment over it and the
/// cell's inputs mounted read-only into `workspace_dir`. It writes no run record; the mount
/// points of the inputs are made in `workspace_dir`, so the caller owns that directory.
///
/// # Errors
/// [`IsolationError`] when the plan, the harness's environment or a mount is refused.
pub(crate) fn compose_container(
    rt: &Runtime,
    isolation: &dyn Isolation, // TRAIT_OBJECT: the runtime's isolation, or a fake in tests
    view: &Cell<'_>,
    workspace_dir: &Path,
    home: &Path,
    inputs: &Inputs,
) -> Result<ContainerPlan, IsolationError> {
    let mut container = isolation.plan(view, &Workspace::new(workspace_dir))?;
    apply_harness_env(&mut container, rt.driver.as_ref(), home)?;
    mount_inputs(&rt.store, &mut container, workspace_dir, inputs)?;
    Ok(container)
}

/// What a run of a cell is given to read: the cell's declared inputs, and each read-only file of
/// the driver's plan, stored as a blob so it is mounted like an input.
///
/// # Errors
/// [`IsolationError::Plan`] when a file cannot be stored.
pub(crate) fn mounted_inputs(
    store: &Store,
    declared: &Inputs,
    files: &[PreparedFile],
) -> Result<Inputs, IsolationError> {
    let mut digests = declared.digests.clone(); // BORROW: the mounted list owns its entries
    for file in files {
        let digest =
            store
                .put_blob(&file.contents, None)
                .map_err(|error| IsolationError::Plan {
                    detail: format!("cannot store `{}`: {error}", file.path),
                })?;
        digests.push(InputDigest {
            path: file.path.as_str().to_owned(), // BORROW: explicit .as_str() makes the owned path
            digest,
        });
    }
    Ok(Inputs { digests })
}

/// Makes the mount point of each input in the workspace, mounts each input of the cell read-only
/// there from its blob in `store`, and checks the whole mount list again.
///
/// The function assumes `workspace_dir` is a directory the caller has just made: empty, with no
/// link in it, and no other writer. It makes directories and files below it without checking for
/// links, and refuses to replace a file, so a link already in place fails the call rather than
/// redirecting it. When a later input is refused, the mount points made for the earlier ones stay
/// in `workspace_dir` and the mounts already added stay in `container`: the caller discards both.
///
/// # Errors
/// [`IsolationError::Plan`] when an input's path leaves the workspace, its mount point cannot be
/// made, or the mount list is refused.
pub(crate) fn mount_inputs(
    store: &Store,
    container: &mut ContainerPlan,
    workspace_dir: &Path,
    inputs: &Inputs,
) -> Result<(), IsolationError> {
    if inputs.digests.is_empty() {
        return Ok(());
    }
    for input in &inputs.digests {
        // The mount point is made here, by the host user, so the engine does not make it as root.
        let relative = Path::new(&input.path);
        if !relative
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
        {
            return Err(IsolationError::Plan {
                detail: format!("the input path `{}` leaves the workspace", input.path),
            });
        }
        let point = workspace_dir.join(relative);
        if let Some(parent) = point.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| local("cannot make an input's directory", &e))?;
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&point)
            .map_err(|e| local("cannot make an input's mount point", &e))?;
        container.mounts.push(MountSpec {
            source: store.layout().blob(&input.digest),
            target: format!("{}/{}", container.workdir.trim_end_matches('/'), input.path),
            mode: MountMode::ReadOnly,
        });
    }
    container.mounts = mounts(container, &MountRoots::from_plan(container)).map_err(|error| {
        IsolationError::Plan {
            detail: error.to_string(), // BORROW: .to_string() gives owned text
        }
    })?;
    Ok(())
}

/// Writes `file` under `root`, refusing to replace a file.
fn write_file(root: &Path, file: &PreparedFile) -> io::Result<Digest> {
    let target = root.join(file.path.as_str()); // BORROW: explicit .as_str()
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)?;
    out.write_all(&file.contents)?;
    drop(out);
    if file.executable {
        mark_executable(&target)?;
    }
    digest_of_file(&target).map_err(|error| io::Error::other(error.to_string()))
}

/// The files the references of a cell lay out: each pin of `comparable` at a path the harness lays
/// out is read from the one extraction the plan's store holds for it and placed at the layout's
/// target, a directory tree at a directory target and a file at a file target. A pin at a path
/// the harness lays out nowhere is another harness's text and stays unused; an inline text is no
/// pin.
///
/// # Errors
/// [`ExecError`] when a pin has no extraction in the runtime's store or its extraction cannot be
/// read.
async fn reference_files(
    rt: &Runtime,
    cell: &CellRun,
    comparable: &Comparable,
) -> Result<Vec<PreparedFile>, ExecError> {
    let mut files = Vec::new();
    for value in comparable.values() {
        let Some(json) = value.value() else { continue };
        for (path, table) in references_in(value.path(), json.as_value()) {
            let Ok(pin) = serde_json::from_value::<ReferencePin>(table) else {
                continue;
            };
            let Some(target) = rt.driver.layout(&path) else {
                continue;
            };
            let source = cell
                .sources
                .iter()
                .find(|entry| *entry.path() == path)
                .and_then(|entry| {
                    if let ValueSource::Derived { from, .. } = entry.source() {
                        from.as_deref()
                    } else {
                        None
                    }
                });
            let plan = |detail: String| IsolationError::Plan { detail };
            let pinned = extraction_of(&rt.pins, &path, source, &pin)
                .await
                .map_err(|e| plan(e.to_string()))?; // BORROW: .to_string() gives owned text
            match target {
                Target::Dir { root, dir } => {
                    let listing = BuildContext::walk()
                        .screen(skip_git)
                        .list(pinned.root())
                        .map_err(|e| plan(format!("`{path}` cannot be read: {e}")))?;
                    for entry in listing.entries() {
                        let rel = RelPath::from_str(&format!("{dir}/{}", entry.rel))
                            .map_err(|e| plan(format!("`{path}`: {e}")))?;
                        let bytes = fs::read(&entry.abs)
                            .map_err(|e| local("cannot read a reference file", &e))?;
                        let mut file = PreparedFile::new(rel, bytes, is_executable(&entry.abs));
                        file.root = root;
                        files.push(file);
                    }
                }
                Target::File { root, path: rel } => {
                    let bytes = fs::read(pinned.root())
                        .map_err(|e| local("cannot read a reference file", &e))?;
                    let mut file = PreparedFile::new(rel, bytes, false);
                    file.root = root;
                    files.push(file);
                }
                // EXHAUSTIVE: a target this core does not know lays out nothing
                _ => {}
            }
        }
    }
    Ok(files)
}

/// Whether the file at `path` has an executable bit.
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    fs::metadata(path).is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0)
}

/// Gives `container` the gateway variable names and the state paths of `driver`: the state paths
/// are made under `home` on the host, and each one's variable names its place in the container.
///
/// # Errors
/// [`IsolationError::Plan`] when the driver names no gateway variables, when a state variable is
/// one the plan already sets, or when a state path cannot be made.
pub fn apply_harness_env(
    container: &mut ContainerPlan,
    driver: &dyn HarnessDriver, // TRAIT_OBJECT: the driver is the binary's choice, or a fake in tests
    home: &Path,
) -> Result<(), IsolationError> {
    let gateway = driver.gateway().ok_or_else(|| IsolationError::Plan {
        detail: format!(
            "the harness driver {} names no gateway variables",
            driver.id()
        ),
    })?;
    let state = driver.state_paths();
    for path in &state {
        if container.env.iter().any(|(name, _)| *name == path.env) {
            return Err(IsolationError::Plan {
                detail: format!("the state variable {} is already set", path.env),
            });
        }
        let here = home.join(path.subpath.as_str()); // BORROW: explicit .as_str()
        let made = if path.kind == StateKind::File {
            here.parent().map_or(Ok(()), fs::create_dir_all)
        } else {
            fs::create_dir_all(&here)
        };
        made.map_err(|e| local("cannot make a state path", &e))?;
    }
    container
        .env
        .extend(layout::state_env(&state, container.home.as_str())); // BORROW: explicit .as_str()
    container.gateway = Some(gateway);
    container.state = state;
    Ok(())
}

/// Waits for `child`, and stops it when the job's cancel carries a cause.
async fn wait_or_cancel(
    child: crate::supervise::spawn::Child,
    mut cancel: watch::Receiver<Option<JobCause>>,
    stop: &spawn::RunStopper,
) -> (Result<Exit, SuperviseError>, Option<JobCause>) {
    let mut cause: Option<JobCause> = *cancel.borrow();
    if cause.is_some() {
        stop.request();
    }
    let wait = child.wait();
    tokio::pin!(wait);
    let mut watching = cause.is_none();
    loop {
        tokio::select! {
            result = &mut wait => return (result, cause),
            changed = cancel.changed(), if watching => match changed {
                Ok(()) => {
                    let seen: Option<JobCause> = *cancel.borrow_and_update();
                    if seen.is_some() {
                        cause = seen;
                        stop.request();
                        watching = false;
                    }
                }
                Err(_) => watching = false,
            },
        }
    }
}

/// Destroys the agent container of a run whose client could not be started or waited for, which
/// was created and recorded before the client was spawned.
// TRAIT_OBJECT: the isolation is held as a trait object by the runtime
async fn destroy_unstarted(
    isolation: &dyn Isolation,
    plan: &ContainerPlan,
    workspace: &Workspace<'_>,
    key: &RunKey,
) {
    let exit = Exit::new(
        ExitStatus::Code { code: 125 },
        Ended::Stopped,
        Vec::new(),
        true,
        Vec::new(),
        Vec::new(),
    );
    // EXPLICIT: a refusal or failure of the destroy stays in the guard's record and the job-close sweep; the run reports the client's error
    let _ = isolation
        .collect_and_destroy(plan, workspace, &exit, key)
        .await;
}

/// The stream a raw file archives, from its name `<stream>.jsonl.gz`.
fn stream_of(path: &Path) -> Option<StreamName> {
    stream_of_raw_file(path.file_name()?.to_str()?)
}

/// Millionths of a dollar in `usd`, rounded; a negative or non-finite cost counts as none.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::as_conversions,
    reason = "the value is rounded, finite and not negative before the cast"
)]
fn micro_usd(usd: f64) -> u64 {
    if usd.is_finite() && usd > 0.0 {
        // CAST: rounded, finite and positive, so the conversion cannot wrap
        (usd * 1_000_000.0).round() as u64
    } else {
        0
    }
}

/// Emits the creation of the run's agent container, now that its record is written.
fn announce_agent(rt: &Runtime, plan: &RunPlan, cid: Option<ContainerId>) {
    if let Some(cid) = cid {
        rt.sink.emit(
            Some(&plan.key),
            EventPayload::container_created(cid, ContainerRole::Agent),
        );
    }
}

/// The body of [`exec_run`].
async fn drive(
    rt: &Runtime,
    plan: &RunPlan,
    _slot: &Slot,
    ctl: &RunControl,
) -> Result<RunOutcome, ExecError> {
    // The caller owns the slot and releases it when it drops; the borrow lasts as long as the run.
    let isolation = require_isolation(rt)?;
    let cell = rt
        .cells
        .get(&plan.cell)
        .ok_or_else(|| IsolationError::Plan {
            detail: "the job holds no record of the run's cell".to_owned(), // BORROW: owned detail
        })?;
    let comparable = plan.stored.as_ref().unwrap_or(&cell.comparable);
    let started_at = now()?;
    let first = manifest_of(
        rt,
        plan,
        cell,
        Integrity::invalid(InvalidReason::Interrupted),
        Vec::new(),
        started_at.clone(), // BORROW: the final manifest repeats the start
        None,
    )?;
    let writer = RunWriter::create(&rt.store, &first, Existing::Refuse)?;
    let layout = rt.store.layout();
    let workspace_dir = layout.run_dir(&plan.key).join("workspace");
    fs::create_dir(&workspace_dir).map_err(|e| local("cannot make the workspace", &e))?;
    let scratch: PathBuf = layout
        .job_dir(&rt.job)
        .join("scratch")
        .join(plan.key.to_string());
    let frames = scratch.join("frames");
    fs::create_dir_all(&frames).map_err(|e| local("cannot make the frame directory", &e))?;

    let view = Cell::new(comparable.values());
    let workspace = Workspace::new(&workspace_dir);
    let home_dir = agent_home(&layout.run_dir(&plan.key));
    let (
        Plan {
            prepared,
            command: headless,
            session: session_spec,
            workspace_files,
            ..
        },
        written,
    ) = stage_cell(rt, cell, comparable, &view, &workspace_dir, &home_dir).await?;

    let session = match session_config(&view)? {
        None => None,
        Some(config) => {
            let spec = session_spec.ok_or_else(|| IsolationError::Plan {
                detail: format!("the harness driver {} cannot run a session", rt.driver.id()),
            })?;
            Some((config, spec))
        }
    };
    let mut command = match &session {
        Some((_, spec)) => spec.command.clone(), // BORROW: the run owns its command
        None => headless,
    };
    if !prepared.env_overlay.is_empty() {
        let mut builder = CommandSpec::builder().argv(command.argv().to_vec()); // BORROW: the new command owns its arguments
        for entry in prepared.env_overlay.iter().chain(command.env_overlay()) {
            builder = builder.env(entry.clone()); // BORROW: the new command owns its entries
        }
        if let Some(cwd) = command.cwd() {
            builder = builder.cwd(cwd.clone()); // BORROW: the new command owns its directory
        }
        command = builder
            .build()
            .map_err(candler_harness::driver::DriverError::from)?;
    }
    // What the driver resolved from the cell, kept with the run: the argv, the variable names the
    // overlay sets and each prepared file.
    let resolved = resolved_record(&command, &prepared.files, &written);
    let mounted = mounted_inputs(&rt.store, &cell.inputs, &workspace_files)?;
    let container = compose_container(
        rt,
        isolation.as_ref(),
        &view,
        &workspace_dir,
        &agent_home(&layout.run_dir(&plan.key)),
        &mounted,
    )?;

    let out_stream = stream("stdout")?;
    let err_stream = stream("stderr")?;
    let mut reader_id = None;
    let mut handle = None;
    let reader = rt.driver.live_reader();
    let framing = reader
        .as_ref()
        .map_or(Framing::Lines, |reader| reader.framing());
    let session_run = match session {
        None => None,
        Some(_) if reader.is_none() => {
            return Err(IsolationError::Plan {
                detail: format!(
                    "the harness driver {} runs a session and reads no live output",
                    rt.driver.id()
                ),
            }
            .into());
        }
        Some((config, spec)) => Some(SessionRun::prepare(
            rt.driver.as_ref(),
            &spec,
            &agent_home(&layout.run_dir(&plan.key)),
            &frames,
            config,
            monotonic_clock(),
        )?),
    };
    let watch = session_run.as_ref().map(SessionRun::watch);
    let mut stdout = OutputSpec::framed(frames.clone(), out_stream.clone(), framing); // BORROW: the spec owns its directory and stream
    if let Some(reader) = reader {
        reader_id = Some(reader.id());
        let (observer, live) = live_observer_with(reader, out_stream, watch);
        stdout = stdout.with_observer(Box::new(observer));
        handle = Some(live);
    }
    let stderr = OutputSpec::framed(frames.clone(), err_stream, Framing::Lines); // BORROW: the spec owns its directory
    let mut outputs = RunOutputs::new(stdout, stderr);
    if let Some(live) = &handle {
        outputs = outputs.with_observer(live.view());
    }
    let mut isolated = isolation
        .run_request(
            &container,
            command,
            Marker::for_run(&plan.key),
            plan.key.clone(), // BORROW: the request owns its key
            outputs,
        )
        .await?;
    // The container exists and is recorded before the client that attaches to it is spawned.
    announce_agent(rt, plan, isolated.container.clone()); // BORROW: the request keeps the id
    // The harness says how its run is stopped; the name differs from the destroy driver's.
    let harness = rt.driver.as_ref();
    isolated.request = isolated.request.with_stop(harness.stop());

    rt.sink.emit(Some(&plan.key), EventPayload::run_started());
    let attempt_began = std::time::Instant::now();
    let attempt_wall = std::time::SystemTime::now();
    let Started {
        mut child,
        end_facts,
    } = match start_attempt(rt, isolated) {
        Ok(started) => started,
        Err(error) => {
            destroy_unstarted(isolation.as_ref(), &container, &workspace, &plan.key).await;
            return Err(error.into());
        }
    };
    let run_stop = spawn::RunStopper::new(
        child.stop_handle(),
        Arc::clone(&end_facts), // BORROW: the stopper shares the run's facts
        plan.key.clone(),       // BORROW: the stopper owns its key
        harness.stop().grace,
    );
    let session_handle: Option<SessionHandle> = match session_run
        .map(|run| run.start(&mut child, run_stop.clone())) // BORROW: the session task owns a stopper
    {
        None => None,
        Some(Ok(handle)) => Some(handle),
        Some(Err(error)) => {
            // EXPLICIT: the child is stopped and left to its own record; the refusal is what the run reports
            let _ = child.stop().await;
            destroy_unstarted(isolation.as_ref(), &container, &workspace, &plan.key).await;
            return Err(error.into());
        }
    };
    let (waited, cause) = wait_or_cancel(child, ctl.cancel.clone(), &run_stop).await; // BORROW: the wait owns a receiver
    let session_outcome = session_handle.map(SessionHandle::finish);
    let exit = match waited {
        Ok(exit) => exit,
        Err(error) => {
            destroy_unstarted(isolation.as_ref(), &container, &workspace, &plan.key).await;
            return Err(error.into());
        }
    };
    let duration_ms = u64::try_from(attempt_began.elapsed().as_millis()).unwrap_or(u64::MAX);
    // What the live reader saw, read before the container goes: a collect command needs the ids.
    let live_view = handle.as_ref().map(spawn::LiveHandle::observed);
    let observed_now = live_view.clone().unwrap_or_default(); // BORROW: the view is read again after the finish
    let specs = rt.driver.collect(&workspace, &observed_now);
    let mut collected = collect_commands(isolation.as_ref(), &container, &specs).await;
    // A session archives its hook log as it runs; the log is not read a second time.
    let archived = session_outcome
        .as_ref()
        .and_then(|outcome| outcome.hook_stream.as_ref())
        .map(|(stream, _)| stream);
    collected.extend(collect_home(&home_dir, &specs, archived));
    let finished = finish_attempt(
        isolation.as_ref(),
        &container,
        &workspace,
        &exit,
        &plan.key,
        end_facts.as_ref(),
    )
    .await;

    // What the reader made of the output.
    let mut reader_failed = false;
    let mut live_failed = false;
    let (mut sessions, mut events) = (Vec::new(), Vec::new());
    if let Some(live) = handle {
        match live.finish() {
            Ok(trace) => {
                sessions = trace.sessions;
                events = trace.events;
            }
            Err(_) => live_failed = true,
        }
    }
    // The streams the run's commands printed, stored as raw files and read offline. A reader that
    // yields sessions makes them the trace; the live reader's are used otherwise.
    let mut extra: Vec<RawFileInfo> = Vec::new();
    let mut collect_ok = finished.collect_ok;
    let mut offline: Option<candler_schemas::primitives::NameVersion> = None;
    let mut offline_sessions = Vec::new();
    let mut offline_events = Vec::new();
    // The servers the cell declares: an export that spells a call `<server>_<tool>` is read
    // against them.
    let declared: Vec<String> = candler_harness::mcp::servers(&view)?
        .map(|servers| servers.into_keys().collect())
        .unwrap_or_default();
    let mut loaded = Vec::new();
    for item in collected {
        let Ok(bytes) = item.output else {
            collect_ok = false;
            continue;
        };
        loaded.extend(rt.driver.loaded_instructions(&item.name, &bytes));
        match rt.driver.offline_reader(&item.name, &declared) {
            Some(reader) => {
                let Ok(read) = read_stream(&frames, &item.name, &bytes, reader) else {
                    collect_ok = false;
                    continue;
                };
                extra.push(read.file);
                match read.trace {
                    Ok((mut found, mut made)) => {
                        if !found.is_empty() && offline.is_none() {
                            offline = Some(read.reader);
                        }
                        offline_sessions.append(&mut found);
                        offline_events.append(&mut made);
                    }
                    Err(_) => reader_failed = true,
                }
            }
            None => match store_stream(&frames, &item.name, Framing::Document, &bytes) {
                Ok(file) => extra.push(file),
                Err(_) => collect_ok = false,
            },
        }
    }
    if let Some(outcome) = &session_outcome {
        if let Some((stream, _)) = &outcome.hook_stream {
            loaded.extend(rt.driver.loaded_instructions(stream, &outcome.hook_bytes));
        }
        if outcome.hook_lost.is_some() {
            collect_ok = false;
        }
    }
    if let Some(identity) = offline {
        reader_id = Some(identity);
        sessions = offline_sessions;
        events = offline_events;
    } else {
        // EXPLICIT: with no offline sessions the live reader's failure is the run's
        reader_failed = reader_failed || live_failed;
    }
    // What the gateway relayed: the census of a harness with no init event, and the starting
    // context of every run. A record that cannot be read or stored whole is a collect failure and
    // never an absent one; a run whose requests carry no tools records neither.
    let mut gateway_init = None;
    let mut context = None;
    if let Some(gateway) = &rt.gateway {
        let name = GATEWAY_STREAM.parse::<StreamName>().ok();
        let relayed = gateway
            .service
            .run_census(&gateway.handle, &plan.key, attempt_wall)
            .await
            .ok();
        let stored = match (name, relayed) {
            (Some(name), Some(bytes)) => store_stream(&frames, &name, Framing::Lines, &bytes)
                .ok()
                .map(|file| (name, bytes, file)),
            _ => None,
        };
        match stored {
            Some((name, bytes, file)) => {
                if rt.driver.census_from_gateway() {
                    gateway_init = census_init(&bytes);
                }
                loaded.extend(rt.driver.loaded_instructions(&name, &bytes));
                context =
                    census_context(&bytes).map(|(frame, kind)| (RawRef::new(name, frame), kind));
                extra.push(file);
            }
            None => collect_ok = false,
        }
    }
    // What the driver resolved from the cell.
    match stream("resolved").map(|name| store_stream(&frames, &name, Framing::Document, &resolved))
    {
        Ok(Ok(file)) => extra.push(file),
        Ok(Err(_)) | Err(_) => collect_ok = false,
    }
    let raw_infos: Vec<RawFileInfo> = exit.raw.iter().cloned().chain(extra).collect(); // BORROW: the run's files are listed once for the header and the seal
    let raw_refs: Vec<RawFileRef> = raw_infos
        .iter()
        .filter_map(|info| {
            stream_of(&info.path).map(|name| RawFileRef::new(name, info.digest.clone())) // BORROW: the header owns the digest
        })
        .collect();
    let reader_name = match reader_id {
        Some(id) => id,
        None => format!("{}@0.0.0", rt.driver.id()).parse().map_err(
            |error: candler_schemas::primitives::FormatError| IsolationError::Plan {
                detail: error.to_string(), // BORROW: .to_string() gives owned text
            },
        )?,
    };
    if let Some((raw, kind)) = context {
        events = with_context_start(&sessions, events, raw, kind);
    }
    let header = TraceHeader::new(reader_name, raw_refs);
    // Records the trace rules refuse are a reader error, and the run keeps an empty trace.
    // BORROW: the header is cloned because the failure arm builds the empty trace from it
    let trace = if let Ok(trace) = TraceFile::new(header.clone(), sessions, events) {
        trace
    } else {
        reader_failed = true;
        TraceFile::new(header, Vec::new(), Vec::new()).map_err(|error| IsolationError::Plan {
            detail: format!("the trace cannot be built: {error}"),
        })?
    };
    let (sessions, events) = (trace.sessions(), trace.events());
    let used = spent(events);
    // What the live reader saw: the session ids, the inventory and the stream's last word.
    // BORROW: the view owns its ids
    let observed = live_view
        .unwrap_or_else(|| Observed::new(sessions.iter().map(|s| s.id().clone()).collect()));
    let facts = if reader_failed {
        TraceFacts::ReaderError
    } else if sessions.is_empty() {
        TraceFacts::Silent
    } else {
        let process = ProcessExit::new(exit.status, exit.ended.into(), exit.stderr_tail.clone()); // BORROW: the exit keeps its tail
        gather::read_facts(rt.driver.classify_end(&process, sessions, &observed), &used)
    };

    // What the run left in its workspace.
    let outputs = if let Ok(mut found) = collect_outputs(&workspace_dir, &specs, &mounted) {
        found.retain(|out| written.get(&out.path) != Some(&out.digest));
        found
    } else {
        collect_ok = false;
        Vec::new()
    };
    let mut evidence = Evidence {
        outputs,
        tree: RunTree::builder()
            .build()
            .map_err(|error| IsolationError::Plan {
                detail: error.to_string(), // BORROW: .to_string() gives owned text
            })?,
    };
    let leaked = input_leak(&evidence, &cell.inputs).is_some();
    match tree_json(&evidence, &mounted) {
        Ok(tree) => evidence.tree = tree,
        Err(_) => collect_ok = false,
    }
    let mut measured = if sessions.is_empty() {
        Vec::new()
    } else {
        census(observed.init.as_ref().or(gateway_init.as_ref())).unwrap_or_default()
    };
    match census_instructions(&loaded) {
        Ok(value) => measured.extend(value),
        Err(_) => collect_ok = false,
    }

    let gateway_failed = match &rt.gateway {
        Some(gateway) => gateway
            .service
            .run_signals(&gateway.handle, &plan.key, attempt_wall)
            .await
            .is_ok_and(|signals| !signals.is_empty()),
        None => false,
    };
    let inspect = finished.outcome.as_ref().and_then(|o| o.inspect.clone()); // BORROW: the outcome keeps its inspect
    let client_exit = match exit.status {
        ExitStatus::Code { code } => Some(code),
        ExitStatus::Signal { .. } => None,
    };
    // A stop goes through the daemon, so the client usually exits by itself with the container's
    // code: a cancel that was asked for counts as the stop unless the deadline came first.
    let stopped = cause.filter(|_| exit.ended != Ended::Deadline);
    let input = EndInput::new()
        .with_client_exit(client_exit)
        .with_container_started(inspect.is_some() || client_exit != Some(125))
        .with_inspect(inspect.clone()) // BORROW: the outcome keeps its own copy
        .with_stop(stopped)
        .with_deadline(exit.ended == Ended::Deadline)
        .with_gateway_failed(gateway_failed)
        .with_trace(facts)
        .with_collect_ok(collect_ok)
        .with_input_leak(leaked)
        .with_attempt(plan.attempt)
        .with_session_stop(
            session_outcome
                .as_ref()
                .is_some_and(|outcome| outcome.forced || outcome.capped),
        )
        .with_session_cap(
            session_outcome
                .as_ref()
                .and_then(session::SessionOutcome::cap),
        )
        .with_session_hooks_incomplete(
            session_outcome
                .as_ref()
                .is_some_and(session::SessionOutcome::hooks_incomplete),
        );
    let end = classify_end(&input);
    // A run whose trace could not be read has no totals, as it has no events.
    let no_totals = RunTotals::default();
    // A session's turns and usage are the sums over its results'; the harness's own totals are
    // the last turn's (the cost it reports is already cumulative).
    let outcome_usage = session_outcome
        .as_ref()
        .and_then(session::SessionOutcome::usage_counted);
    let session_totals = session_outcome
        .as_ref()
        .map(session::SessionOutcome::turns_counted)
        .filter(|counted| *counted > 0)
        .map(|counted| {
            RunTotals::new(
                outcome_usage
                    .clone()
                    .or_else(|| observed.totals.usage.clone()), // BORROW: the session totals own their copy
                observed.totals.cost_usd.clone(), // BORROW: the session totals own their copy
                Some(serde_json::Value::from(counted)),
            )
        });
    let totals = if reader_failed || sessions.is_empty() {
        &no_totals
    } else {
        session_totals.as_ref().unwrap_or(&observed.totals)
    };
    measured.extend(run_values(&RunFacts::new(
        &end.ended_by,
        client_exit,
        duration_ms,
        events,
        totals,
    )));
    measured.extend(provenance_values(
        &rt.eval_infra,
        &cell.packages,
        cell.config_clean,
    ));
    if let Some(outcome) = &session_outcome {
        let own_end = end.invalid.is_none();
        measured.extend(session_values(&outcome.measures(
            &end.ended_by,
            own_end,
            end.hooks_incomplete,
        )));
        if let Some(control) = &cell.control {
            measured.extend(control_values(control));
        }
    }

    let integrity = end.invalid.map_or(Integrity::Valid, Integrity::invalid);
    let last = manifest_of(
        rt,
        plan,
        cell,
        integrity,
        measured,
        started_at,
        Some(now()?),
    )?;
    let mut raw_files: Vec<RawStreamFile> = raw_infos
        .iter()
        .filter_map(|info| {
            stream_of(&info.path)
                .map(|name| RawStreamFile::new(name, info.path.clone(), info.digest.clone())) // BORROW: the file list owns its path and digest
        })
        .collect();
    if let Some((stream, info)) = session_outcome
        .as_ref()
        .and_then(|outcome| outcome.hook_stream.as_ref())
    {
        raw_files.push(RawStreamFile::new(
            stream.clone(),      // BORROW: the file list owns its stream name
            info.path.clone(),   // BORROW: the file list owns its path
            info.digest.clone(), // BORROW: the file list owns its digest
        ));
    }
    // The seal syncs every file and directory it writes, so it runs off the async workers.
    let tree = evidence.tree;
    let outputs_root = workspace_dir.clone(); // BORROW: the seal task owns its copy of the root
    tokio::task::spawn_blocking(move || {
        seal_run(writer, &outputs_root, &last, &tree, &raw_files, &trace)
    })
    .await
    .map_err(|error| StoreError::Io {
        op: "seal a run",
        path: rt.store.layout().run_dir(&plan.key),
        source: io::Error::other(error),
    })??;
    // EXPLICIT: the scratch directory holds only what the seal moved or no longer needs
    let _ = fs::remove_dir_all(&scratch);

    rt.sink.emit(
        Some(&plan.key),
        EventPayload::run_ended(end.ended_by.clone(), Some(exit.status)), // BORROW: the outcome keeps its own copy
    );
    let usage = used.usage();
    ctl.meter.add(usage.tokens, micro_usd(usage.cost_usd));
    Ok(RunOutcome {
        key: plan.key.clone(), // BORROW: the outcome owns the key
        status: if end.invalid.is_none() {
            RunStatus::Measured
        } else {
            RunStatus::Invalid
        },
        ended_by: end.ended_by,
        invalid: end.invalid,
        inspect,
        usage,
        retry: end.retry,
    })
}

#[cfg(test)]
mod tests;
