//! The fixed names of the container's world: where the workspace is mounted, the home directory,
//! the user, the label keys and the expiry margin. Production code reads them from here; a test
//! states its expected values as literals and never imports this module.

use std::path::{Path, PathBuf};
use std::time::Duration;

use candler_harness::spec::{AGENT_HOME, AGENT_WORKDIR, StatePath};

/// The workspace directory inside the container.
pub(crate) const CONTAINER_WORKDIR: &str = AGENT_WORKDIR;

/// The home directory inside the container.
pub(crate) const CONTAINER_HOME: &str = AGENT_HOME;

/// The variables that place a harness's state under `home` inside the container: one per state
/// path, named by the path's variable and valued `<home>/<subpath>`. A run and a control
/// container give the harness its state through this one function.
#[must_use]
pub(crate) fn state_env(state: &[StatePath], home: &str) -> Vec<(String, String)> {
    state
        .iter()
        .map(|path| {
            (
                path.env.clone(), // BORROW: the caller owns its names
                format!(
                    "{}/{}",
                    home.trim_end_matches('/'),
                    path.subpath.as_str() // BORROW: explicit .as_str()
                ),
            )
        })
        .collect()
}

/// The label that names the job.
pub(crate) const LABEL_JOB: &str = "candler.job";

/// The label that names the run, in its path form.
pub(crate) const LABEL_RUN: &str = "candler.run";

/// The label that names the experiment digest.
pub(crate) const LABEL_EXPERIMENT: &str = "candler.experiment";

/// The label that names the job a control container runs for. It is not [`LABEL_JOB`]: no sweep
/// selects a control container, and the guard never destroys it.
pub(crate) const LABEL_CONTROL_JOB: &str = "candler.control_job";

/// The label that names the container's role.
pub(crate) const LABEL_ROLE: &str = "candler.role";

/// How long past the run's deadline a container may live before it expires on its own.
pub(crate) const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

/// Where the agent's Python environment lives in the container. The env image builds it there,
/// and each agent container mounts a fresh volume at this path, which docker fills from the image,
/// so the agent can install into its own environment while the root filesystem stays read-only.
pub(crate) const CONTAINER_ENV: &str = "/opt/env";

/// The version of the sandbox contract: how the agent's container is isolated and what it is
/// given. A manifest records it as `provenance.sandbox_contract`. It is a `name@version` of
/// Candler's own mechanism, apart from any treatment's own `v<n>` contract line, and is bumped
/// only when the container changes what the agent gets.
pub(crate) const SANDBOX_CONTRACT: &str = "candler-container@1";

/// The directory under which a control call (a short-lived `docker run` outside any job) keeps its
/// record dir while it runs: `<store>/control`. Never a job's `children/`. A surface that builds an
/// image builds the docker client over this directory.
#[must_use]
pub fn control_dir(store_root: &Path) -> PathBuf {
    store_root.join("control")
}

/// The lock file that serialises the build of the image `tag`: `<store>/images/<tag>.lock`.
#[must_use]
pub(crate) fn image_lock_path(store_root: &Path, tag: &str) -> PathBuf {
    store_root.join("images").join(format!("{tag}.lock"))
}
