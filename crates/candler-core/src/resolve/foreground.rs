//! The resolver of a foreground check: the one a caller runs in its own process, before there is
//! any job, so its processes belong to no job and report no event. It reads the image and the
//! harness through docker, under the store's control directory.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use candler_harness::driver::HarnessDriver;
use candler_harness::spec::AgentSetting;

use crate::isolation::assets::build_contexts;
use crate::isolation::docker::{ClientEnv, DockerCli};
use crate::isolation::image::DockerImageService;
use crate::isolation::layout;
use crate::ops::error::OpError;
use crate::resolve::config::Config;
use crate::resolve::preflight::Resolver;
use crate::resolve::reference::PinStore;
use crate::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep};
use crate::resolve::steps::{ExecutionServices, register_execution_steps};
use crate::supervise::{Discard, EventSink, Supervisor};

/// The services the foreground preflight runs on.
pub struct Foreground {
    /// The docker client of the check.
    pub cli: DockerCli,
    /// The pins of the references this command's plan and its resolutions share.
    pub pins: Arc<PinStore>,
    /// The resolver with every step of the foreground check registered.
    pub resolver: Resolver,
    /// The build context of the gateway's sidecar image.
    pub gateway_context: PathBuf,
}

/// Builds the docker client and the image service over one supervisor, and composes on them the
/// resolver with the preflight steps of the image, the harness, the references and the ground
/// truth registered. The harness is the registry's `driver`: it reads the
/// image's version and says which versions are supported, and its base context builds the base
/// image.
///
/// # Errors
/// [`OpError`], whose failures name the caller's `verb`, when the assets cannot be written, the
/// control directory cannot be made, or the docker client cannot be built.
pub fn foreground(
    verb: &'static str,
    config: Arc<Config>,
    root: &Path,
    driver: &Arc<dyn HarnessDriver>,
    truth: GroundTruth,
) -> Result<Foreground, OpError> {
    let assets =
        build_contexts(root, driver.base_image().context).map_err(|e| OpError::failed(verb, e))?;
    let control = layout::control_dir(root);
    std::fs::create_dir_all(&control).map_err(|e| OpError::failed(verb, e))?;
    // TRAIT_OBJECT: the foreground checks belong to no job and report no event
    let sink: Arc<dyn EventSink> = Arc::new(Discard);
    let supervisor = Arc::new(Supervisor::new(sink));
    let env = ClientEnv::from_process();
    let cli = DockerCli::new(Arc::clone(&supervisor), env.clone(), control)
        .map_err(|e| OpError::failed(verb, e))?; // BORROW: the client owns its env
    let driver = Arc::clone(driver);
    let images = DockerImageService::new(
        Arc::clone(&supervisor),
        cli.clone(), // BORROW: the service owns its client
        env,
        assets.images,
        Arc::clone(&driver),
    );
    let services = ExecutionServices {
        pins: Arc::new(PinStore::new(Arc::clone(&supervisor))),
        supervisor,
        images: Arc::new(images),
        harness_supported: driver.supported(),
        session_capable: !driver.answer(AgentSetting::SessionMode).is_refused(),
    };
    let step = GroundTruthStep::new(truth, Arc::clone(&services.pins))
        .map_err(|e| OpError::failed(verb, e))?;
    let resolver = register_execution_steps(Resolver::new(config), &services, step)
        .map_err(|e| OpError::failed(verb, e))?;
    Ok(Foreground {
        cli,
        pins: Arc::clone(&services.pins),
        resolver,
        gateway_context: assets.gateway,
    })
}
