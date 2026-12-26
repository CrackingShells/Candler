//! The preflight steps that resolve the identity of the harness and the image.

pub mod egress;
pub mod env;
pub mod gateway;
pub mod ground_truth;
pub mod identity;
pub mod image;
pub mod reference_pin;
pub mod secrets;
pub mod session;

use std::sync::Arc;

use self::egress::EgressStep;
use self::identity::HarnessIdentityStep;
use self::image::ImageIdStep;
use self::reference_pin::ReferencePinStep;
use self::session::SessionModeStep;
use super::preflight::{ResolveError, Resolver};
use super::reference::PinStore;
use crate::isolation::image::ImageService;
use crate::supervise::Supervisor;

/// What the image and harness steps need from the outside.
pub struct ExecutionServices {
    /// The supervisor that runs the version probes.
    pub supervisor: Arc<Supervisor>,
    /// The plan's pins: one store, shared by every step that pins or reads a reference. The
    /// ground-truth step handed to [`register_execution_steps`] is made over the same store.
    pub pins: Arc<PinStore>,
    // TRAIT_OBJECT: the service is docker, or a fake in tests
    /// Provides the image.
    pub images: Arc<dyn ImageService>,
    /// The harness versions the driver supports.
    pub harness_supported: semver::VersionReq,
    /// Whether the harness's driver runs sessions.
    pub session_capable: bool,
}

/// Registers the two steps that read the references of a file, in the order `candler run` has
/// them: the reference pins, then the ground truth over the same pin store.
///
/// # Errors
/// [`ResolveError`] when a step name is already registered, or a step name is malformed.
pub(crate) fn register_reference_steps(
    resolver: Resolver,
    pins: &Arc<PinStore>,
    ground_truth: ground_truth::GroundTruthStep,
) -> Result<Resolver, ResolveError> {
    let reference_pin = ReferencePinStep::new(Arc::clone(pins))?;
    resolver
        .register(Box::new(reference_pin))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(ground_truth)) // TRAIT_OBJECT: steps of different types are registered side by side
}

/// Registers the preflight steps of an experiment's execution on `resolver`, in the order their
/// values depend on one another: the reference pins, then the ground truth (a gate: an image that
/// would hold evaluator-only bytes is never built), then the image, then the harness (it reads the
/// image), then the session mode, then the egress allowlist. The secret and gateway steps have
/// their own registrars, [`secrets::register_secret_step`] and [`gateway::register_gateway_step`].
///
/// The steps that pin or read a reference share `services.pins`, so a reference is pinned and
/// extracted once for every cell this resolver resolves:
/// [`crate::runner::references::resolve_each`] resolves every cell of an experiment through one
/// resolver.
///
/// Each step clones the services it holds, so `services` stays with the caller.
///
/// # Errors
/// [`ResolveError`] when a step name is already registered, or a step name is malformed.
pub fn register_execution_steps(
    resolver: Resolver,
    services: &ExecutionServices,
    ground_truth: ground_truth::GroundTruthStep,
) -> Result<Resolver, ResolveError> {
    let image = ImageIdStep::new(Arc::clone(&services.images), Arc::clone(&services.pins))?;
    let harness = HarnessIdentityStep::new(
        Arc::clone(&services.images),
        services.harness_supported.clone(), // BORROW: the step owns its requirement
    )?;
    let session = SessionModeStep::new(services.session_capable)?;
    let egress = EgressStep::new()?;
    register_reference_steps(resolver, &services.pins, ground_truth)?
        .register(Box::new(image))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(harness))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(session))? // TRAIT_OBJECT: steps of different types are registered side by side
        .register(Box::new(egress)) // TRAIT_OBJECT: steps of different types are registered side by side
}

#[cfg(test)]
mod guard_ref_context;
#[cfg(test)]
mod guard_reference_pin;
#[cfg(test)]
mod guard_secrets_step;
#[cfg(test)]
mod guard_settings_out_of_cell;
