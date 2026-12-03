//! What a job is given and what it returns.

use std::path::PathBuf;
use std::sync::Arc;

use candler_schemas::execution::{Budget, DigestRef, ExperimentFile, JobEnd};
use candler_schemas::primitives::Digest;
use candler_schemas::refusal::RefusalRecord;
use futures::future::BoxFuture;
use tokio::sync::watch;

use crate::evaluation::engine::RunSelection;
use crate::resolve::layers::Resolution;
use crate::runner::evidence::InputDigest;
use crate::runner::plan::RunPlan;
use crate::runner::references::ReferencePins;
use crate::runner::{RunOutcome, Runtime};

/// Everything the supervisor of a job needs, written to the job directory by `candler run` and
/// read back by the detached supervisor.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobSpec {
    /// The experiment file.
    pub experiment: ExperimentFile,
    /// The resolution of the experiment: the first treatment level's, and the only one of a file
    /// with at most one level.
    pub resolution: Resolution,
    /// The resolution of every treatment level in declared order; empty for a file with at most
    /// one level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<Resolution>,
    /// The references the experiment's cells hold, each with the pin it was given when the job
    /// was planned. The supervisor plans from them and pins each source again before it stages.
    #[serde(default, skip_serializing_if = "ReferencePins::is_empty")]
    pub references: ReferencePins,
    /// The plans of the runs to start, in order.
    pub plans: Vec<RunPlan>,
    /// The job's budget.
    pub budget: Budget,
    /// Whether `--force` was given: the supervisor plans again under the experiment lock and
    /// must accept the same deviations the foreground check accepted.
    pub force: bool,
    /// The files every run of the job is given, by workspace path, with the digest of the blob
    /// in the store each is mounted from read-only.
    pub inputs: Vec<InputDigest>,
    /// The evaluator-only inputs as `{kind, digest}`: they are recorded in each run's manifest and
    /// never mounted, copied or shown to the agent.
    pub evaluation_inputs: Vec<DigestRef>,
}

impl JobSpec {
    /// The resolution of each treatment level in declared order: the one resolution of a job
    /// with at most one level.
    #[must_use]
    pub fn level_resolutions(&self) -> &[Resolution] {
        if self.levels.is_empty() {
            std::slice::from_ref(&self.resolution)
        } else {
            self.levels.as_slice() // BORROW: explicit .as_slice()
        }
    }
}

/// Everything the supervisor of an evaluate job needs, written to the job directory by `candler
/// evaluate` and read back by the detached supervisor. Every path is absolute, resolved by the
/// launcher, and the store is the one the job's own directory is in.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EvaluateSpec {
    /// The suite file.
    pub suite: PathBuf,
    /// The digest of the suite file's bytes when the launcher read it: the supervisor refuses a
    /// suite that changed since.
    pub suite_digest: Digest,
    /// The plug-in directories, each holding one manifest.
    pub plugin_dirs: Vec<PathBuf>,
    /// The root under which the plug-in environments are built.
    pub env_root: PathBuf,
    /// Which runs to grade.
    pub selection: RunSelection,
    /// A flat deadline for every request, in seconds; `None` leaves each request's deadline to
    /// the sum of its items' deadlines plus a margin.
    pub request_deadline_secs: Option<u64>,
}

/// What the job directory's spec file holds: the spec of the kind of job it is. A run job's file
/// is the bytes of its [`JobSpec`] and no more, so the digest the job record keeps is the digest of
/// the same document. The enum is exhaustive on purpose: a match over it in this workspace fails to
/// build when a kind of job is added, instead of falling into a wildcard arm.
///
/// A job spec is version-locked: only the supervisor that the same executable spawns reads it, and
/// `ps` shows `-` for a spec it cannot read. That is why the strict `ExperimentFile` and `Budget`
/// it embeds are safe there. An evaluate job's file is the bytes of its [`EvaluateSpec`].
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[expect(
    clippy::exhaustive_enums,
    reason = "the binary matches every kind of job, and a new kind must fail its build"
)]
#[expect(
    clippy::large_enum_variant,
    reason = "a spec file holds one spec at a time, and `JobSpec` stays the plain struct its users take"
)]
pub enum JobSpecFile {
    /// The spec of a job `candler run` starts.
    Run(JobSpec),
    /// The spec of a job `candler evaluate` starts.
    Evaluate(EvaluateSpec),
}

impl From<JobSpec> for JobSpecFile {
    fn from(spec: JobSpec) -> Self {
        Self::Run(spec)
    }
}

/// How a job ended and what its runs did.
#[derive(Debug, Clone, PartialEq)]
pub struct JobOutcome {
    /// How the job ended.
    pub end: JobEnd,
    /// The outcome of every run the job started.
    pub runs: Vec<RunOutcome>,
    /// The record of the error that refused the job at start, when one did; the supervisor writes
    /// it to the job's `refusal.json` before `job.ended`.
    pub refusal: Option<RefusalRecord>,
}

/// Why a job is being stopped from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum JobCause {
    /// `candler kill`.
    Killed,
    /// A job cap was reached.
    BudgetStop,
}

/// The handle the job's supervisor uses to stop the job.
#[derive(Debug, Clone)]
pub struct JobControl {
    /// Sending a cause stops every run; runs hold the receiving side.
    pub cancel: Arc<watch::Sender<Option<JobCause>>>,
}

/// The body of a job: what the supervisor runs once it owns the job.
pub type JobBody = fn(Runtime, JobSpec, JobControl) -> BoxFuture<'static, JobOutcome>;
