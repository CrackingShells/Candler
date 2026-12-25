//! What a caller supplies to an operation, and what an operation answers with when a record and a
//! failure come together.

use std::path::PathBuf;
use std::sync::Arc;

use crate::runner::evidence::provenance::EvalInfra;
use crate::runner::harnesses::Harnesses;
use crate::supervise::{Discard, EventSink};

use super::error::OpError;

/// What a caller supplies. Every operation takes one.
///
/// The core also reads the process environment, which no field here replaces: what Docker, the
/// configuration files, the gateway and git read from it is read from the caller's process.
#[derive(Clone)]
#[non_exhaustive]
pub struct Context {
    /// The working directory, an absolute path: relative paths given to an operation are relative
    /// to it, and the project configuration is found from it. Used by every operation that reads a path, a
    /// configuration or a store.
    pub cwd: PathBuf,
    /// The store the caller names (`--store` or `CANDLER_STORE`), which wins over the
    /// configuration's `store.root`. Used by every operation that opens a store.
    pub store: Option<PathBuf>,
    /// The harness drivers the caller ships. Used by the operations that resolve, run or ingest.
    pub harnesses: Harnesses,
    /// The executable that answers `supervise --job <id>`. Used by the operations that start a
    /// job: running and evaluating.
    pub supervisor_exe: PathBuf,
    /// Which build of the evaluation infrastructure the caller is. Used by the operation that
    /// supervises a job, which records it in each run.
    pub eval_infra: EvalInfra,
    /// Where the events of the children an operation spawns go. Used by the operations that spawn
    /// processes: resolving and evaluating.
    pub sink: Arc<dyn EventSink>,
}

impl Context {
    /// A context with no store named, an unrecorded build and a sink that drops every event. A
    /// caller that has more sets the fields.
    #[must_use]
    pub fn new(cwd: PathBuf, harnesses: Harnesses, supervisor_exe: PathBuf) -> Self {
        Self {
            cwd,
            store: None,
            harnesses,
            supervisor_exe,
            eval_infra: EvalInfra::default(),
            // TRAIT_OBJECT: the caller chooses the sink
            sink: Arc::new(Discard),
        }
    }
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Context")
            .field("cwd", &self.cwd)
            .field("store", &self.store)
            .field("harnesses", &self.harnesses)
            .field("supervisor_exe", &self.supervisor_exe)
            .field("eval_infra", &self.eval_infra)
            .finish_non_exhaustive()
    }
}

/// The answer of an operation that did some or all of its work and can still have failed: the
/// record of what was done, and the failure when there is one.
#[derive(Debug)]
#[expect(
    clippy::exhaustive_structs,
    reason = "a caller takes both parts, and there is no third"
)]
pub struct Outcome<T> {
    /// What was done.
    pub record: T,
    /// Why the operation did not do all of it, or nothing.
    pub error: Option<OpError>,
}
