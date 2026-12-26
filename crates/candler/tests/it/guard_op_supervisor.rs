//! Guard for a caller that lives on after it started a job: it collects no child but the
//! supervisor `job.json` records. The guards that need a supervisor of their own are in
//! candler-core, beside the job runtime.
//!
//! The test binary re-executes itself as the caller, so that what it waits for is its own.
#![cfg(test)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use candler_core::jobs::dir::JobDir;
use candler_core::jobs::events::JobEvents;
use candler_core::ops::context::Context;
use candler_core::ops::kill::{kill, kill_targets};
use candler_core::ops::list_jobs::list_jobs;
use candler_core::ops::wait::wait;
use candler_core::store::Store;
use candler_core::supervise::EventSink as _;
use candler_schemas::execution::{EventPayload, JobEnd, JobRecord, JobState, SupervisorIdentity};
use candler_schemas::primitives::{Digest, JobId};
use candler_schemas::process::ProcessStart;
use rustix::process::{Pid, WaitId, WaitIdOptions};

use crate::drivers;

/// The case the re-executed caller runs.
const ENV_CASE: &str = "CANDLER_TEST_CALLER_CASE";
/// The directory the caller works in.
const ENV_WORLD: &str = "CANDLER_TEST_CALLER_WORLD";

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
            "others" => leaves_other_children(&world).await,
            other => panic!("no such case: {other}"),
        }
    });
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
