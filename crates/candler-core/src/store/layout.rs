//! Every path of a store, built in one place.

use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr as _;

use candler_schemas::primitives::{Digest, JobId, NameVersion, RequestId, RunKey};
use candler_schemas::raw::StreamName;

use super::StoreError;

/// The name of the marker file at the root of a store.
const MARKER: &str = "store.json";
/// The extension of a finished outcome file.
pub(crate) const OUTCOME_EXTENSION: &str = "jsonl";
/// The file name of a run's manifest.
pub(crate) const MANIFEST_FILE: &str = "manifest.json";
/// The file name of a run's normalised trace.
pub(crate) const TRACE_FILE: &str = "trace.jsonl";
/// The name of the directory of a run's raw streams.
pub(crate) const RAW_DIR: &str = "raw";
/// The suffix of a finished raw file: `<stream>.jsonl.gz`.
pub(crate) const RAW_SUFFIX: &str = ".jsonl.gz";
/// The suffix of an outcome file that is still being written.
const PARTIAL_SUFFIX: &str = ".partial";

/// The file name of the finished raw file of `stream`.
pub(crate) fn raw_file_name(stream: &StreamName) -> String {
    format!("{stream}{RAW_SUFFIX}")
}

/// The stream a finished raw file archives, from its file name; `None` when `name` is not
/// `<stream>.jsonl.gz` with a valid stream name. The inverse of [`raw_file_name`].
pub(crate) fn stream_of_raw_file(name: &str) -> Option<StreamName> {
    StreamName::from_str(name.strip_suffix(RAW_SUFFIX)?).ok()
}

/// The paths of a store rooted at one directory; it is the only code that builds a store path.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct StoreLayout {
    root: PathBuf,
}

impl StoreLayout {
    /// Lays out a store under `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The root directory.
    #[must_use]
    pub fn root<'a>(&'a self) -> &'a Path {
        self.root.as_path()
    }

    /// The marker file `store.json`.
    #[must_use]
    pub(crate) fn marker(&self) -> PathBuf {
        self.root.join(MARKER)
    }

    /// The directory that holds the run directories.
    #[must_use]
    pub fn runs_dir(&self) -> PathBuf {
        self.root.join("runs")
    }

    /// The directory of one run: `runs/<cell hex>-r<replicate>-a<attempt>`.
    #[must_use]
    pub fn run_dir(&self, run: &RunKey) -> PathBuf {
        self.runs_dir().join(run.to_string())
    }

    /// The directory that receives the unfinished runs a retry moved aside: `runs/.replaced/<key>-<n>`.
    #[must_use]
    pub(crate) fn replaced_dir(&self, run: &RunKey, n: u32) -> PathBuf {
        self.runs_dir().join(".replaced").join(format!("{run}-{n}"))
    }

    /// The manifest of a run.
    #[must_use]
    pub fn manifest(&self, run: &RunKey) -> PathBuf {
        self.run_dir(run).join(MANIFEST_FILE)
    }

    /// The workspace tree of a run.
    #[must_use]
    pub fn tree(&self, run: &RunKey) -> PathBuf {
        self.run_dir(run).join("tree.json")
    }

    /// The normalised trace of a run.
    #[must_use]
    pub fn trace(&self, run: &RunKey) -> PathBuf {
        self.run_dir(run).join(TRACE_FILE)
    }

    /// The seal of a run: present once the run is complete.
    #[must_use]
    pub fn done(&self, run: &RunKey) -> PathBuf {
        self.run_dir(run).join("run.done")
    }

    /// The directory of a run's raw streams.
    #[must_use]
    pub fn raw_dir(&self, run: &RunKey) -> PathBuf {
        self.run_dir(run).join(RAW_DIR)
    }

    /// The finished raw file of one stream of a run.
    #[must_use]
    pub fn raw(&self, run: &RunKey, stream: &StreamName) -> PathBuf {
        self.raw_dir(run).join(raw_file_name(stream))
    }

    /// The directory that holds the blobs.
    #[must_use]
    pub fn blobs_dir(&self) -> PathBuf {
        self.root.join("blobs")
    }

    /// The file of a blob: `blobs/<hex>`.
    #[must_use]
    pub fn blob(&self, digest: &Digest) -> PathBuf {
        self.blobs_dir().join(digest.hex())
    }

    /// The directory that holds the outcome files of every run.
    #[must_use]
    pub fn outcomes_dir(&self) -> PathBuf {
        self.root.join("outcomes")
    }

    /// The directory of one run's outcome files, one subdirectory per evaluator.
    #[must_use]
    pub fn run_outcomes_dir(&self, run: &RunKey) -> PathBuf {
        self.outcomes_dir().join(run.to_string())
    }

    /// The directory of one evaluator's outcome files for a run.
    #[must_use]
    pub(crate) fn evaluator_dir(&self, run: &RunKey, evaluator: &NameVersion) -> PathBuf {
        self.run_outcomes_dir(run).join(evaluator.as_str()) // BORROW: explicit .as_str() instead of Deref coercion
    }

    /// The finished outcome file of one request.
    #[must_use]
    pub fn outcome(&self, run: &RunKey, evaluator: &NameVersion, request: &RequestId) -> PathBuf {
        self.evaluator_dir(run, evaluator)
            .join(format!("{request}.{OUTCOME_EXTENSION}"))
    }

    /// The outcome file of one request while it is being written.
    #[must_use]
    pub fn outcome_partial(
        &self,
        run: &RunKey,
        evaluator: &NameVersion,
        request: &RequestId,
    ) -> PathBuf {
        self.evaluator_dir(run, evaluator)
            .join(format!("{request}.{OUTCOME_EXTENSION}{PARTIAL_SUFFIX}"))
    }

    /// The directory that holds the job directories.
    #[must_use]
    pub(crate) fn jobs_dir(&self) -> PathBuf {
        self.root.join("jobs")
    }

    /// The sorted names of the visible entries of `jobs/`; a store with no job has no such
    /// directory and no names. A name need not be a job id.
    ///
    /// # Errors
    /// The error of the listing.
    pub fn job_names(&self) -> io::Result<Vec<String>> {
        super::visible_names(&self.jobs_dir()).map_err(|error| {
            if let StoreError::Io { source, .. } = error {
                source
            } else {
                io::Error::other(error)
            }
        })
    }

    /// The directory of one job.
    #[must_use]
    pub fn job_dir(&self, job: &JobId) -> PathBuf {
        self.jobs_dir().join(job.as_str()) // BORROW: explicit .as_str() instead of Deref coercion
    }

    /// The lock file of the supervisor of one experiment.
    #[must_use]
    pub fn experiment_lock(&self, experiment: &Digest) -> PathBuf {
        self.root
            .join("experiments")
            .join(experiment.hex())
            .join("lock")
    }
}
