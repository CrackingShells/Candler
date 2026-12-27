//! Starting a job: its id, the digest of its spec, the record of its directory and the
//! environment of its supervisor, which [`detach`] then starts.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use candler_schemas::execution::{JobRecord, JobState, SupervisorIdentity};
use candler_schemas::primitives::{Digest, JobId, SecretName};
use serde::Serialize;
use sha2::Digest as _;

use super::RuntimeError;
use super::detach::{DetachArgs, DetachedJob, detach};
use crate::jobs::dir::JobDir;
use crate::ops::context::Context;
use crate::ops::error::OpError;
use crate::store::layout::StoreLayout;
use crate::supervise::platform::process_start;

/// The variable that tells a job's supervisor which store the launcher used. The launcher found
/// the store from its working directory, so the root travels in this variable rather than being
/// found again.
pub(crate) const STORE_ENV: &str = "CANDLER_STORE_ROOT";

/// The variables of the launcher a supervisor with a declared environment is given, besides the
/// secrets and [`STORE_ENV`].
const ENV_ALLOWLIST: [&str; 6] = [
    "PATH",
    "HOME",
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "DOCKER_HOST",
    "DOCKER_CONTEXT",
];

/// What of the launcher's environment a supervisor is given, besides the store root.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub(crate) enum SupervisorEnv<'a> {
    /// The allowlist as the launcher has it, and these secrets.
    Declared(&'a [SecretName]),
    /// Everything, so that the evaluators inherit it.
    Inherited,
}

/// Numbers the ids one process mints.
static MINTED: AtomicU64 = AtomicU64::new(0);

/// The digest of a job's spec: `sha256:` and the hex of the SHA-256 of its bytes. It is the one
/// the supervisor checks against `job.json` before it reads the bytes as a spec.
///
/// # Errors
/// [`RuntimeError::SpecDigest`] when the digest cannot be written down.
pub fn spec_digest(bytes: &[u8]) -> Result<Digest, RuntimeError> {
    super::session::digest_of(bytes)
}

/// A new job id: a `UUIDv7` whose time is now, in milliseconds, and whose other bits come from the
/// SHA-256 of the clock to the nanosecond, the process id and a count. The job's directory is
/// made with the id and refuses one that is already there.
///
/// # Errors
/// [`RuntimeError::Detach`] when the clock is before 1970 or the id is malformed.
fn mint_job_id() -> Result<JobId, RuntimeError> {
    let fail = |detail: String| RuntimeError::Detach { detail };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| fail(e.to_string()))?;
    let count = MINTED.fetch_add(1, Ordering::Relaxed);
    let mut hasher = sha2::Sha256::new();
    hasher.update(now.as_nanos().to_be_bytes());
    hasher.update(std::process::id().to_be_bytes());
    hasher.update(count.to_be_bytes());
    let bits = hasher
        .finalize()
        .iter()
        .take(10)
        .fold(0_u128, |acc, byte| (acc << 8) | u128::from(*byte))
        >> 6;
    let rand_a = (bits >> 62) & 0xfff;
    let rand_b = bits & ((1_u128 << 62) - 1);
    let millis = now.as_millis();
    let uuid = (millis << 80) | (0x7 << 76) | (rand_a << 64) | (0b10 << 62) | rand_b;
    uuid::Uuid::from_u128(uuid)
        .hyphenated()
        .to_string()
        .parse::<JobId>()
        .map_err(|e| fail(e.to_string()))
}

/// Writes the directory of a new job in `store` for `spec`, and starts [`Context::supervisor_exe`]
/// as its supervisor, in [`Context::cwd`] and with the environment `env` names. Returns once the supervisor holds the job's lock, never
/// waiting for the job.
///
/// # Errors
/// [`OpError::Failed`] for `verb` when the spec cannot be written down, the directory cannot be
/// made or the supervisor does not start, which leaves the directory as it is;
/// [`OpError::Runtime`] when the task that starts it is lost.
pub(crate) async fn launch<T: Serialize>(
    verb: &'static str,
    context: &Context,
    store: &StoreLayout,
    spec: &T,
    env: SupervisorEnv<'_>,
) -> Result<(JobDir, DetachedJob), OpError> {
    let bytes = serde_json::to_vec(spec).map_err(|e| OpError::failed(verb, e))?;
    let digest = spec_digest(bytes.as_slice()).map_err(|e| OpError::failed(verb, e))?; // BORROW: explicit .as_slice()
    let id = mint_job_id().map_err(|e| OpError::failed(verb, e))?;
    let record = JobRecord::builder()
        .id(id.clone()) // BORROW: the record owns its id
        .supervisor(own_identity().map_err(|e| OpError::failed(verb, e))?)
        .spec_digest(digest)
        .state(JobState::Running)
        .build()
        .map_err(|e| OpError::failed(verb, e))?;
    let dir = JobDir::create(store, id, &record).map_err(|e| OpError::failed(verb, e))?;
    let args = DetachArgs {
        exe: context.supervisor_exe.clone(), // BORROW: the args own their path
        cwd: context.cwd.clone(),            // BORROW: the args own their path
        job_dir: dir.path().to_path_buf(),   // BORROW: the args own their path
        spec: bytes,
        env: supervisor_env(env, store),
    };
    let started = tokio::task::spawn_blocking(move || detach(args))
        .await
        .map_err(|e| OpError::Runtime {
            detail: e.to_string(),
        })?
        .map_err(|e| OpError::failed(verb, e))?;
    Ok((dir, started))
}

/// The variables a supervisor is started with. A secret's value goes only here: the job's spec,
/// records and log hold none.
fn supervisor_env(env: SupervisorEnv<'_>, store: &StoreLayout) -> Vec<(String, String)> {
    let held = |name: &str| {
        std::env::var(name)
            .ok()
            .map(|value| (name.to_owned(), value)) // BORROW: the pair owns its name
    };
    let mut vars: Vec<(String, String)> = match env {
        SupervisorEnv::Declared(secrets) => ENV_ALLOWLIST
            .iter()
            .copied()
            .chain(secrets.iter().map(SecretName::as_str))
            .filter_map(held)
            .collect(),
        SupervisorEnv::Inherited => std::env::vars_os()
            .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
            .filter(|(name, _)| name != STORE_ENV)
            .collect(),
    };
    let root = store.root().display().to_string();
    vars.push((STORE_ENV.to_owned(), root)); // BORROW: the pair owns its name
    vars
}

/// The identity of this process: its id and the time it started.
///
/// # Errors
/// [`RuntimeError::Job`] when the identity is refused.
pub fn own_identity() -> Result<SupervisorIdentity, RuntimeError> {
    let pid = std::process::id();
    SupervisorIdentity::new(pid, process_start(pid)).map_err(|e| RuntimeError::Job {
        detail: e.to_string(),
    })
}

#[cfg(test)]
mod allowlist_tests {
    use super::ENV_ALLOWLIST;

    /// Guards: the supervisor reads the machine configuration (the model upstream's CA) from the
    /// same directory as the launcher, so the allowlist carries the variable that names it.
    ///
    /// Oracle: the variable `ConfigEnv::from_process` reads for the configuration directory.
    ///
    /// Bite: `XDG_CONFIG_HOME` removed from the allowlist (red here).
    #[test]
    fn the_supervisor_is_given_the_launchers_config_home() {
        assert!(
            ENV_ALLOWLIST.contains(&"XDG_CONFIG_HOME"),
            "the supervisor would read another configuration than the launcher's"
        );
    }
}

#[cfg(test)]
mod working_directory_tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::{SupervisorEnv, launch};
    use crate::ops::context::Context;
    use crate::runner::harnesses::Harnesses;
    use crate::store::layout::StoreLayout;

    /// Guards: a supervisor finds the project configuration from its working directory, so it
    /// starts in the caller's [`Context::cwd`], which need not be the caller's process's.
    ///
    /// Oracle: the working directory a script started as the supervisor prints with `pwd -P`,
    /// against the directory the context names.
    ///
    /// Bite: `current_dir` removed from `detach` (the script prints this crate's directory).
    #[tokio::test]
    async fn the_supervisor_starts_in_the_callers_working_directory() {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let root = scratch.path().canonicalize().expect("a real path");
        let work = root.join("work");
        fs::create_dir(&work).expect("a working directory");
        fs::create_dir_all(root.join("store/jobs")).expect("a store");
        let exe = root.join("supervisor.sh");
        let script = "#!/bin/sh\npwd -P > \"$CANDLER_STORE_ROOT/started-in\"\n";
        fs::write(&exe, script).expect("a script");
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).expect("a mode");

        let context = Context::new(work.clone(), Harnesses::new([]), exe);
        let store = StoreLayout::new(&root.join("store"));
        // the script takes no lock, so the launch itself is refused
        let started = launch("run", &context, &store, &(), SupervisorEnv::Declared(&[])).await;
        assert!(started.is_err(), "a script that takes no lock was started");

        let printed = fs::read_to_string(root.join("store/started-in")).expect("the directory");
        assert_eq!(printed.trim_end(), work.display().to_string());
    }
}
