//! The evaluator environment, built once per lock digest by the production preflight step.

use std::fs;
use std::future::Future;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::fakes::events::Silent;
use crate::fixtures::template::built_in_place;
use candler_core::evaluation::registry::{EnvironmentKey, EnvironmentStep, Registry};
use candler_core::resolve::config::{Config, UserConfig};
use candler_core::resolve::layers::ResolveInput;
use candler_core::resolve::preflight::Resolver;
use candler_core::supervise::Supervisor;

/// The root of the plug-in environments that holds the environment of the `uv` project `project`
/// (a directory with a `pyproject.toml` and a `uv.lock`): built by [`EnvironmentStep`], which runs
/// `uv sync --frozen` and writes `ready` itself, the first time a test of this build asks, and
/// shared by every later one. The environment is built in its final directory under a lock, so
/// the paths the virtual environment records stay true, and a build that was killed leaves no
/// `ready` and is built again. The template is keyed by [`EnvironmentKey::of_files`] over the lock
/// and the project file, so a changed lock builds a new one and removes the old. `scratch` is the
/// directory the template lives under.
///
/// The environment sits at `EnvironmentKey::dir` below the returned root, where the engine looks
/// for it; a world that runs `candler evaluate` links the root as its environments directory.
///
/// # Panics
///
/// Panics when the project's files cannot be read or when the sync does not succeed.
#[must_use]
pub fn evaluator_env(project: &Path, scratch: &Path) -> PathBuf {
    let lock = project.join("uv.lock");
    let pyproject = project.join("pyproject.toml");
    let key = on_a_runtime(EnvironmentKey::of_files(&lock, &pyproject))
        .unwrap_or_else(|e| panic!("the environment key of {}: {e}", project.display()));
    built_in_place(
        scratch,
        "env",
        key.digest(),
        |env_root| key.dir(env_root).join("ready").is_file(),
        |env_root| {
            // The step reads a plug-in, so the project is given as one: a manifest that names it.
            let stub = scratch
                .join("templates")
                .join(format!("env.stub-{}", std::process::id()));
            drop(fs::remove_dir_all(&stub));
            fs::create_dir_all(&stub).unwrap_or_else(|e| panic!("create {}: {e}", stub.display()));
            symlink(project, stub.join("env")).unwrap_or_else(|e| panic!("link the project: {e}"));
            fs::write(stub.join("plugin.toml"), STUB)
                .unwrap_or_else(|e| panic!("write the stub: {e}"));
            let registry = Registry::load(&[stub.join("plugin.toml")])
                .unwrap_or_else(|e| panic!("load the stub plug-in: {e}"));
            let plugin = registry
                .plugins()
                .values()
                .next()
                .unwrap_or_else(|| panic!("a plug-in in the registry"));
            on_a_runtime(sync(plugin, env_root));
            drop(fs::remove_dir_all(&stub));
            let ready = key.dir(env_root).join("ready");
            assert!(ready.is_file(), "the step marked {} ready", ready.display());
        },
    )
}

/// The manifest of the plug-in whose only purpose is to name the project to the step.
const STUB: &str = r#"schema = "plugin-manifest/2"
name = "evaluator-env"
version = "0.1.0"
command = ["true"]

[protocol]
major = 1
minor = 0

[environment]
kind = "uv"
project = "env"
lock = "env/uv.lock"
"#;

/// Runs `future` to its end on a runtime of its own, on its own thread, so a test that is already
/// inside a runtime can call this.
fn on_a_runtime<T: Send>(future: impl Future<Output = T> + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("a runtime")
                    .block_on(future)
            })
            .join()
            .unwrap_or_else(|_| panic!("the runtime thread panicked"))
    })
}

/// Runs the preflight step of `plugin` into `env_root`.
async fn sync(plugin: &candler_core::evaluation::registry::Plugin, env_root: &Path) {
    let supervisor = Arc::new(Supervisor::new(Arc::new(Silent)));
    let step = EnvironmentStep::for_plugin(plugin, env_root, supervisor)
        .unwrap_or_else(|e| panic!("the step name: {e}"))
        .unwrap_or_else(|| panic!("a uv environment"));
    let config = Config::new(env_root.to_path_buf(), None, UserConfig::default(), None);
    Resolver::new(Arc::new(config))
        .register(Box::new(step))
        .unwrap_or_else(|e| panic!("register the step: {e}"))
        .resolve(ResolveInput::new(Vec::new()))
        .await
        .unwrap_or_else(|e| panic!("the environment preflight: {e}"));
}
