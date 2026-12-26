//! What a caller supplies to an operation, and what an operation answers with when a record and a
//! failure come together.

use std::path::PathBuf;
use std::sync::Arc;

use crate::resolve::config::{Config, ConfigEnv};
use crate::resolve::preflight::Resolver;
use crate::resolve::store_root::{resolve_with_store, resolved_root};
use crate::runner::evidence::provenance::EvalInfra;
use crate::runner::harnesses::Harnesses;
use crate::store::Store;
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
    /// to it, the project configuration is found from it, and a job's supervisor starts in it.
    /// Used by every operation that reads a path, a configuration or a store.
    pub cwd: PathBuf,
    /// The store the caller names (`--store` or `CANDLER_STORE`), which wins over the
    /// configuration's `store.root`. Used by every operation that opens a store.
    pub store: Option<PathBuf>,
    /// The harness drivers the caller ships. Used by the operations that resolve, run or ingest.
    pub harnesses: Harnesses,
    /// The executable that answers `supervise --job <id>`, an absolute path. Used by the operations that start a
    /// job: running and evaluating.
    pub supervisor_exe: PathBuf,
    /// Which build of the evaluation infrastructure the caller is. Used by the operation that
    /// supervises a job, which records it in each run.
    pub eval_infra: EvalInfra,
    /// Where the events of the children an operation spawns go. Used by the operation that
    /// evaluates; the checks that resolving runs belong to no job and report nothing.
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

    /// The configuration found from the working directory and the process environment.
    ///
    /// # Errors
    /// [`OpError::Failed`] for `verb` when a configuration file is unreadable.
    pub fn config(&self, verb: &'static str) -> Result<Arc<Config>, OpError> {
        Config::load(&self.cwd, &ConfigEnv::from_process())
            .map(Arc::new)
            .map_err(|e| OpError::failed(verb, e))
    }

    /// The root of the store every operation uses, found with no preflight step.
    ///
    /// # Errors
    /// The errors of [`Context::config`], [`OpError::Failed`] when the values cannot be layered,
    /// and [`OpError::Coded`] when no store is named.
    pub async fn store_root(&self, verb: &'static str) -> Result<PathBuf, OpError> {
        self.store_root_from(verb, &self.config(verb)?).await
    }

    /// [`Context::store_root`] for an operation that has loaded its configuration already.
    pub(crate) async fn store_root_from(
        &self,
        verb: &'static str,
        config: &Arc<Config>,
    ) -> Result<PathBuf, OpError> {
        let resolver = Resolver::new(Arc::clone(config));
        let resolution = resolve_with_store(self.store.as_deref(), config, &resolver)
            .await
            .map_err(|e| OpError::failed(verb, e))?;
        resolved_root(&resolution).map_err(OpError::refused_by)
    }

    /// The store at [`Context::store_root`]. An operation opens it once and passes it down.
    ///
    /// # Errors
    /// The errors of [`Context::store_root`], and [`OpError::Failed`] when the root holds no
    /// store.
    pub async fn open_store(&self, verb: &'static str) -> Result<Store, OpError> {
        let root = self.store_root(verb).await?;
        Store::open(&root).map_err(|e| OpError::failed(verb, e))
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
