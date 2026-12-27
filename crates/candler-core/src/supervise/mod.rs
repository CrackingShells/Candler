//! Process supervision: spawning children in their own group with a child record, stopping them by escalation, and reaping a group from its record.
//!
//! A [`Supervisor`] spawns each child in a process group of its own, with exactly the environment
//! the request names and the marker in `CANDLER_RUN`, and writes the child's record to disk before
//! [`Supervisor::spawn`] returns. The supervisor reports what happens to a child as events to an
//! [`EventSink`], which owns the envelope's position, job and time.
//!
//! There is no `unsafe` code here, so a child does not die with its supervisor: no parent-death
//! signal is armed. A lost supervisor leaves the children to be found from their records.

use std::io;
use std::sync::Arc;

use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::{RunKey, Timestamp};

use self::signal::{Guard, OsSignaller};
use self::stop::StraySweeper;

pub(crate) mod git;
pub mod hook;
pub(crate) mod http;
pub(crate) mod output;
pub(crate) mod platform;
pub mod reap;
pub(crate) mod record;
pub(crate) mod refusal;
pub mod spawn;
pub mod stop;

/// Signal delivery and the guard that decides what may be signalled.
pub(crate) mod signal;

/// Why a spawn, a wait or a stop failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SuperviseError {
    /// A spawn request that was asked to build before a required field was set.
    #[error("spawn request field is missing (`{field}` was not set)")]
    MissingField {
        /// The name of the field.
        field: &'static str,
    },
    /// A spawn request that cannot be carried out; the detail never holds an environment value.
    #[error("spawn request is invalid: {detail}")]
    InvalidRequest {
        /// What is wrong with it.
        detail: String,
    },
    /// The operating system refused to start the program.
    #[error("cannot start {program}: {source}")]
    Spawn {
        /// The program, as the request names it.
        program: String,
        /// The operating-system error.
        #[source]
        source: io::Error,
    },
    /// A file or process operation failed.
    #[error("{context}: {source}")]
    Io {
        /// What was being done.
        context: &'static str,
        /// The operating-system error.
        #[source]
        source: io::Error,
    },
    /// A `/proc/<pid>/stat` line that does not hold the start time.
    #[error("process stat line is malformed: {detail}")]
    ProcStat {
        /// What is wrong with it.
        detail: String,
    },
    /// An event or a record that the schemas refuse.
    #[error("event is invalid: {detail}")]
    Event {
        /// What the schema reported.
        detail: String,
    },
    /// A child that is still running after `SIGKILL`.
    #[error("process {pid} did not exit after SIGKILL")]
    Survived {
        /// The process id of the child.
        pid: u32,
    },
    /// A time that cannot be read or written.
    #[error("clock is unreadable: {detail}")]
    Clock {
        /// What went wrong.
        detail: String,
    },
}

/// Where a supervisor sends its events. The sink owns the envelope's `seq`, `job_id` and `at`.
pub trait EventSink: Send + Sync {
    /// Takes an event about the run `run`, or about no run.
    fn emit(&self, run: Option<&RunKey>, payload: EventPayload);
}

/// A sink that drops every event: what it would report belongs to no job's log.
#[derive(Debug, Default, Clone, Copy)]
pub struct Discard;

impl EventSink for Discard {
    fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
}

/// Spawns children, stops them and reaps them, reporting to an [`EventSink`].
pub struct Supervisor {
    // TRAIT_OBJECT: the sink is chosen by the job runner and by tests
    pub(crate) sink: Arc<dyn EventSink>,
    // TRAIT_OBJECT: the sweeper is injected by the isolation backend
    pub(crate) sweeper: Option<Arc<dyn StraySweeper>>,
    /// The table of children and the only path to a signal.
    pub(crate) guard: Arc<Guard>,
}

impl Supervisor {
    /// A supervisor that reports to `sink`.
    #[must_use]
    pub fn new(sink: Arc<dyn EventSink>) -> Self {
        // TRAIT_OBJECT: the sink is chosen by the job runner and by tests
        Self {
            sink,
            sweeper: None,
            guard: Arc::new(Guard::new(Arc::new(OsSignaller))),
        }
    }

    /// The guard that holds this supervisor's children and is the only path to a signal, so that
    /// a sweeper can be built over it and then installed with [`Supervisor::with_sweeper`].
    #[must_use]
    pub(crate) fn guard(&self) -> Arc<Guard> {
        Arc::clone(&self.guard)
    }

    /// The same supervisor with `sweeper` called after every group kill to find and kill the
    /// processes of the run that left the group.
    #[must_use]
    // TRAIT_OBJECT: the sweeper is injected by the isolation backend
    pub fn with_sweeper(mut self, sweeper: Arc<dyn StraySweeper>) -> Self {
        self.sweeper = Some(sweeper);
        self
    }
}

impl std::fmt::Debug for Supervisor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Supervisor").finish_non_exhaustive()
    }
}

/// The current time as a wire timestamp.
pub(crate) fn now() -> Result<Timestamp, SuperviseError> {
    jiff::Timestamp::now()
        .to_string()
        .parse::<Timestamp>()
        .map_err(|e| SuperviseError::Clock {
            detail: e.to_string(),
        })
}

#[cfg(test)]
mod tests;
