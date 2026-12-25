//! Guards for a caller that lives on after it started a job: the supervisor is its child, and it
//! collects that child and no other.
//!
//! The test binary re-executes itself as the caller, so that what it waits for is its own. The
//! supervisor of a stopped or awaited job is the real one `guard_cli_kill_live` re-executes.
#![cfg(test)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use candler_core::jobs::dir::JobDir;
use candler_core::jobs::events::{JobEvents, TailPos};
use candler_core::jobs::lost::has_started;
use candler_core::jobs::runtime::launch::own_identity;
use candler_core::ops::context::Context;
use candler_core::ops::kill::{kill, kill_targets};
use candler_core::ops::list_jobs::list_jobs;
use candler_core::ops::wait::wait;
use candler_core::store::Store;
use candler_core::supervise::EventSink as _;
use candler_schemas::execution::{
    EventPayload, JobEnd, JobRecord, JobState, StopStep, SupervisorIdentity,
};
use candler_schemas::listing::KillRow;
use candler_schemas::primitives::{Digest, JobId};
use candler_schemas::process::ProcessStart;
use candler_test_std::wait::{HANG, until};
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, WaitOptions};

use crate::drivers;

/// The case the re-executed caller runs.
const ENV_CASE: &str = "CANDLER_TEST_CALLER_CASE";
/// The directory the caller works in.
const ENV_WORLD: &str = "CANDLER_TEST_CALLER_WORLD";
/// The store a recorded child writes its identity into.
const ENV_RECORD: &str = "CANDLER_TEST_RECORDED_STORE";

/// The jobs of the cases: lowercase hyphenated `UUIDv7`s.
const JOB: &str = "01890000-0000-7000-8000-000000000051";

/// The fake client, as the fixture file holds it.
const FAKE: &str = include_str!("../fixtures/cli/docker");

/// A child of the caller, ended and collected when the case is over if the case did not.
struct Held(Child);

impl Drop for Held {
    fn drop(&mut self) {
        // EXPLICIT: a child that was collected has nothing left to signal or wait for
        drop(self.0.kill());
        drop(self.0.wait());
    }
}

/// Runs the case `case` in a caller of its own: this binary, re-executed in a fresh directory
/// that holds a store, with the fake docker client first on the path.
fn in_a_caller(case: &str) {
    let world = tempfile::tempdir().expect("a directory");
    Store::init(&world.path().join("store")).expect("a store");
    let bin = world.path().join("bin");
    fs::create_dir(&bin).expect("a directory");
    let docker = bin.join("docker");
    fs::write(&docker, FAKE).expect("the fake client");
    fs::set_permissions(&docker, fs::Permissions::from_mode(0o755)).expect("a mode");
    fs::write(bin.join("docker.log"), "").expect("the call log");
    let out = Command::new(std::env::current_exe().expect("this binary"))
        .args(["--exact", "guard_op_supervisor::caller", "--nocapture"])
        .env(ENV_CASE, case)
        .env(ENV_WORLD, world.path())
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", world.path())
        .env("XDG_STATE_HOME", world.path().join("state"))
        .env_remove("CANDLER_STORE")
        .output()
        .expect("the caller runs");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{said}");
    assert!(said.contains("1 passed"), "the caller did not run: {said}");
}

/// The re-exec entry of the caller; it guards nothing itself. It does nothing unless
/// `CANDLER_TEST_CALLER_CASE` names a case: run on its own it is an empty test.
///
/// Guards: none (re-exec entry of this module's guards).
/// Oracle: none.
/// Bite: none.
#[test]
fn caller() {
    let Ok(case) = std::env::var(ENV_CASE) else {
        return;
    };
    let world = PathBuf::from(std::env::var_os(ENV_WORLD).expect("a directory"));
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    runtime.block_on(async {
        match case.as_str() {
            "stop" => stops_its_job(&world).await,
            "wait" => waits_for_its_job(&world).await,
            "list" => lists_its_job(&world).await,
            "others" => leaves_other_children(&world).await,
            "lingering" => answers_before_the_exit(&world).await,
            other => panic!("no such case: {other}"),
        }
    });
}

/// The re-exec entry of a child that records itself as the supervisor of the job and stays until
/// its input closes; it guards nothing itself. It does nothing unless
/// `CANDLER_TEST_RECORDED_STORE` names a store: run on its own it is an empty test.
///
/// Guards: none (re-exec entry of one of this module's guards).
/// Oracle: none.
/// Bite: none.
#[test]
fn recorded_child() {
    let Some(root) = std::env::var_os(ENV_RECORD) else {
        return;
    };
    let store = Store::open(Path::new(&root)).expect("a store");
    let dir = JobDir::open(store.layout(), &job()).expect("the job directory");
    dir.set_supervisor(own_identity().expect("an identity"))
        .expect("the record");
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink()).expect("the input");
}

fn job() -> JobId {
    JOB.parse().expect("a job id")
}

/// The directory of the job, made in the store of `world` with `supervisor` recorded.
fn job_of(world: &Path, supervisor: SupervisorIdentity) -> JobDir {
    let record = JobRecord::builder()
        .id(job())
        .supervisor(supervisor)
        .spec_digest(
            format!("sha256:{}", "0".repeat(64))
                .parse::<Digest>()
                .expect("a digest"),
        )
        .state(JobState::Running)
        .build()
        .expect("a job record");
    let store = Store::open(&world.join("store")).expect("a store");
    JobDir::create(store.layout(), job(), &record).expect("a job directory")
}

/// A library caller that names the store of `world`.
fn context(world: &Path) -> Context {
    let mut context = Context::new(
        world.to_path_buf(),
        drivers::builtin().clone(),
        env!("CARGO_BIN_EXE_candler").into(),
    );
    context.store = Some(world.join("store"));
    context
}

/// Starts the real supervisor of a job of no runs as a child of this process, and returns once
/// its body waits. Like a launcher of a job, this process keeps no wait on it.
fn start_job(world: &Path) -> (JobDir, Held) {
    let dir = job_of(world, own_identity().expect("an identity"));
    let child = Held(
        Command::new(std::env::current_exe().expect("this binary"))
            .args([
                "--exact",
                "guard_cli_kill_live::kill_live::supervisor_child",
                "--nocapture",
            ])
            .env("CANDLER_TEST_KILL_LIVE_JOB", JOB)
            .env("CANDLER_TEST_KILL_LIVE_STORE", world.join("store"))
            .env("CANDLER_TEST_KILL_LIVE_WORK", world)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the supervisor"),
    );
    until("the supervisor to serve the job", HANG, || {
        world.join("ready").exists() && has_started(&dir).expect("the log")
    });
    (dir, child)
}

fn pid_of(child: &Held) -> Pid {
    i32::try_from(child.0.id())
        .ok()
        .and_then(Pid::from_raw)
        .expect("a process id")
}

/// Returns once `child` has exited, and leaves it to be waited for.
fn await_exit(child: &Held) {
    rustix::process::waitid(
        WaitId::Pid(pid_of(child)),
        WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
    )
    .expect("the child exits");
}

/// Whether the process `child` was spawned as is no longer this process's to wait for.
fn collected(child: &Held) -> bool {
    rustix::process::waitpid(Some(pid_of(child)), WaitOptions::NOHANG)
        .is_err_and(|error| error == rustix::io::Errno::CHILD)
}

async fn stops_its_job(world: &Path) {
    let (dir, supervisor) = start_job(world);
    let context = context(world);
    let targets = kill_targets(&context, None).await.expect("the targets");
    assert_eq!(targets, [JOB]);
    let outcome = kill(&context, &targets).await.expect("the stop");
    assert!(outcome.error.is_none(), "{:?}", outcome.error);
    assert_eq!(
        outcome.record.jobs,
        [KillRow::Stopped {
            id: JOB.to_owned(),
            end: JobEnd::Killed,
        }]
    );
    let signalled = JobEvents::open(&dir)
        .and_then(|events| events.tail(TailPos(0)))
        .expect("the log")
        .events
        .iter()
        .find_map(|envelope| {
            if let EventPayload::ProcessStopStep {
                step: StopStep::Signal,
                outcome,
                ..
            } = envelope.event()
            {
                Some(outcome.clone())
            } else {
                None
            }
        });
    // The step waits for the leader to be gone, which an unwaited child is not everywhere.
    assert_eq!(
        signalled,
        Some(Some("signal sent; leader exited within grace".to_owned()))
    );
    assert!(collected(&supervisor), "the supervisor is a zombie");
}

async fn waits_for_its_job(world: &Path) {
    let (_dir, supervisor) = start_job(world);
    rustix::process::kill_process(pid_of(&supervisor), Signal::TERM).expect("the signal");
    await_exit(&supervisor);
    let context = context(world);
    let waited = wait(&context, &job()).await.expect("the end");
    assert_eq!(waited.end, JobEnd::Killed);
    assert!(collected(&supervisor), "the supervisor is a zombie");
}

async fn lists_its_job(world: &Path) {
    let (_dir, supervisor) = start_job(world);
    rustix::process::kill_process(pid_of(&supervisor), Signal::TERM).expect("the signal");
    await_exit(&supervisor);
    let listed = list_jobs(&context(world)).await.expect("the jobs");
    assert!(listed.error.is_none(), "{:?}", listed.error);
    assert!(collected(&supervisor), "the supervisor is a zombie");
}

async fn leaves_other_children(world: &Path) {
    let spawn = || Held(Command::new("true").spawn().expect("a child"));
    let (mut named, mut unnamed) = (spawn(), spawn());
    await_exit(&named);
    await_exit(&unnamed);
    // The record names a child's id with the start of another process.
    let other_start =
        SupervisorIdentity::new(named.0.id(), ProcessStart::darwin(1, 0)).expect("an identity");
    let dir = job_of(world, other_start);
    let events = JobEvents::open(&dir).expect("the log");
    events.emit(None, EventPayload::job_started());
    events.emit(None, EventPayload::job_ended(JobEnd::Completed));
    let context = context(world);
    list_jobs(&context).await.expect("the jobs");
    wait(&context, &job()).await.expect("the end");
    let targets = kill_targets(&context, None).await.expect("the targets");
    kill(&context, &targets).await.expect("the stop");
    for child in [&mut named, &mut unnamed] {
        let status = child.0.try_wait().expect("still this process's child");
        assert!(status.is_some());
    }
}

async fn answers_before_the_exit(world: &Path) {
    let dir = job_of(world, own_identity().expect("an identity"));
    let mut lingering = Held(
        Command::new(std::env::current_exe().expect("this binary"))
            .args(["--exact", "guard_op_supervisor::recorded_child"])
            .env(ENV_RECORD, world.join("store"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("a child"),
    );
    until("the child to record itself", HANG, || {
        dir.record().expect("the record").supervisor().pid() == lingering.0.id()
    });
    let events = JobEvents::open(&dir).expect("the log");
    events.emit(None, EventPayload::job_started());
    events.emit(None, EventPayload::job_ended(JobEnd::Completed));
    let waited = tokio::time::timeout(HANG, wait(&context(world), &job()))
        .await
        .expect("the wait ends while the child runs")
        .expect("the end");
    assert_eq!(waited.end, JobEnd::Completed);
    assert!(
        lingering.0.try_wait().expect("the child").is_none(),
        "the child had exited"
    );
}

/// Guards: a long-lived caller that starts a job and stops it gets the record when the
/// supervisor exits, not when the grace ends, and keeps no zombie.
///
/// Oracle: the signal step in the job's log, which saw the leader exit, and `waitpid` on the
/// supervisor, which the system answers with `ECHILD` once it has been waited for.
///
/// Bite: `collect_supervisor` waits for nothing.
#[test]
fn a_caller_that_starts_and_stops_a_job_keeps_no_zombie() {
    in_a_caller("stop");
}

/// Guards: a long-lived caller that only waits for the job it started keeps no zombie.
///
/// Oracle: `waitpid` on a supervisor that had exited, unwaited, before the wait began.
///
/// Bite: the follow loop collects nothing.
#[test]
fn a_caller_that_waits_for_its_job_keeps_no_zombie() {
    in_a_caller("wait");
}

/// Guards: a long-lived caller that only lists its jobs keeps no zombie.
///
/// Oracle: `waitpid` on a supervisor that had exited, unwaited, before the jobs were listed.
///
/// Bite: the listing collects nothing.
#[test]
fn a_caller_that_lists_its_jobs_keeps_no_zombie() {
    in_a_caller("list");
}

/// Guards: only the process whose id and start `job.json` records is collected.
///
/// Oracle: two exited children of the caller, one whose id the record names with another start
/// and one it does not name; the standard library still waits for both after the job was listed,
/// waited for and stopped.
///
/// Bite: `collect_supervisor` does not compare the start.
#[test]
fn another_child_is_never_collected() {
    in_a_caller("others");
}

/// Guards: a supervisor that has logged its job's end and does not exit delays no wait for long.
///
/// Oracle: a child recorded as the supervisor, which exits only when its input closes, still
/// runs when the wait has answered.
///
/// Bite: the follow loop waits for the child to exit before it answers with the end.
#[test]
fn a_wait_ends_though_the_supervisor_has_not_exited() {
    in_a_caller("lingering");
}
