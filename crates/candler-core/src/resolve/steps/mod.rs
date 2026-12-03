//! The preflight steps that resolve the identity of the harness and the treatment and the image.

pub mod egress;
pub mod env;
pub mod gateway;
pub mod ground_truth;
pub mod identity;
pub mod image;
pub mod plugin_environment;
pub mod reference_pin;
pub mod secrets;
pub mod session;

use std::sync::Arc;

use self::egress::EgressStep;
use self::identity::{HarnessIdentityStep, TreatmentIdentityStep};
use self::image::ImageIdStep;
use self::plugin_environment::PluginEnvironmentStep;
use self::reference_pin::ReferencePinStep;
use self::session::SessionModeStep;
use super::preflight::{ResolveError, Resolver};
use super::reference::PinStore;
use crate::isolation::image::ImageService;
use crate::supervise::Supervisor;
use candler_harness::skills::SkillTree;

/// What the image, harness and treatment steps need from the outside.
pub struct M2bServices {
    /// The supervisor that runs the version probes.
    pub supervisor: Arc<Supervisor>,
    // TRAIT_OBJECT: the service is docker, or a fake in tests
    /// Provides the image.
    pub images: Arc<dyn ImageService>,
    /// The harness versions the driver supports.
    pub harness_supported: semver::VersionReq,
    /// Whether the harness's driver runs sessions.
    pub session_capable: bool,
    /// Where the harness reads the treatment's skills.
    pub skills: SkillTree,
}

/// Registers the preflight steps on `resolver`, in the order their values depend on one another:
/// the plug-in environment first (it supplies the image step's values, among them `ref:` entries),
/// then the reference pins, then the treatment (the shim of the retired form, pinned the same
/// way), then the ground truth (a gate: an image that would hold evaluator-only bytes is never
/// built), then the image, then the harness (it reads the image), then the session mode, then the
/// egress allowlist.
///
/// One [`PinStore`] is made here and shared by the steps that pin or read a reference, so a
/// reference is pinned and extracted once for every cell this resolver resolves; the planner
/// (depth 4) resolves a plan's cells through one resolver.
///
/// Each step clones the services it holds, so `services` stays with the caller.
///
/// # Errors
/// [`ResolveError`] when a step name is already registered, or a step name is malformed.
pub fn register_m2b_steps(
    resolver: Resolver,
    services: &M2bServices,
    ground_truth: ground_truth::GroundTruthStep,
) -> Result<Resolver, ResolveError> {
    let pins = Arc::new(PinStore::new(Arc::clone(&services.supervisor)));
    let image = ImageIdStep::new(
        Arc::clone(&services.images),
        Arc::clone(&services.supervisor),
    )?
    .with_pins(Arc::clone(&pins));
    let ground_truth = ground_truth.with_pins(Arc::clone(&pins));
    let reference_pin = ReferencePinStep::new(Arc::clone(&pins))?;
    let harness = HarnessIdentityStep::new(
        Arc::clone(&services.images),
        services.harness_supported.clone(), // BORROW: the step owns its requirement
    )?;
    let treatment = TreatmentIdentityStep::new(Arc::clone(&services.supervisor), services.skills)?
        .with_pins(pins);
    let session = SessionModeStep::new(services.session_capable)?;
    let plugin_environment = PluginEnvironmentStep::new()?;
    let egress = EgressStep::new()?;
    resolver
        .register(Box::new(plugin_environment))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(reference_pin))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(treatment))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(ground_truth))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(image))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(harness))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(session))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(egress)) // TRAIT_OBJECT: steps of different types are registered side by side
}
