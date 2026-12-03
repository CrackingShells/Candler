//! The identity steps: the harness that drives the agent and the treatment that configures it.
//!
//! Both identities are typed roots. They come from the settings `request.harness` and
//! `request.treatment`, which a cell never holds, and enter the cell only through the values these
//! steps derive at `harness` and `treatment`. The treatment step is the shim of the retired
//! `[treatment]` form: `manifest_v2` deletes it.

use std::str::FromStr;
use std::sync::Arc;

use candler_harness::skills::SkillTree;
use candler_schemas::execution::{HarnessIdentity, HarnessRequest, TreatmentSpec};
use candler_schemas::primitives::{FieldPath, FormatError, NameToken};
use candler_schemas::values::JsonValue;
use futures::future::BoxFuture;

use crate::isolation::image::ImageService;
use crate::isolation::model::{ImageId, ImageRef};
use crate::resolve::legacy;
use crate::resolve::preflight::{
    CheckResult, PreflightError, PreflightStep, ResolveContext, StepReport,
};
use crate::resolve::reference::PinStore;
use crate::supervise::Supervisor;
use candler_schemas::execution::paths;

fn failed(detail: String) -> PreflightError {
    PreflightError::Failed { detail }
}

fn path_of(text: &str) -> Result<FieldPath, PreflightError> {
    FieldPath::from_str(text).map_err(|e| failed(e.to_string()))
}

/// Reads the setting or value at `text` as a `T`.
fn read<T: serde::de::DeserializeOwned>(
    ctx: &ResolveContext,
    text: &str,
) -> Result<T, PreflightError> {
    let path = path_of(text)?;
    let found = ctx
        .get(&path)
        .ok_or_else(|| failed(format!("`{text}` has no value")))?;
    // BORROW: `.clone()` hands the JSON to the deserializer, which takes it by value
    serde_json::from_value(found.as_value().clone())
        .map_err(|e| failed(format!("`{text}` is not valid: {e}")))
}

fn json_of<T: serde::Serialize>(value: &T) -> Result<JsonValue, PreflightError> {
    let json = serde_json::to_value(value).map_err(|e| failed(e.to_string()))?;
    JsonValue::new(json).map_err(|e| failed(e.to_string()))
}

/// Derives `harness`: the name the request asks for and the version of that harness in the image.
pub struct HarnessIdentityStep {
    name: NameToken,
    // TRAIT_OBJECT: the service is docker, or a fake in tests
    images: Arc<dyn ImageService>,
    supported: semver::VersionReq,
}

impl HarnessIdentityStep {
    /// A step that reads the version through `images` and accepts the versions `supported` names.
    ///
    /// # Errors
    /// [`FormatError`] when the step name is not a name token.
    // TRAIT_OBJECT: the service is docker, or a fake in tests
    pub fn new(
        images: Arc<dyn ImageService>,
        supported: semver::VersionReq,
    ) -> Result<Self, FormatError> {
        Ok(Self {
            name: NameToken::from_str("harness_identity@1")?,
            images,
            supported,
        })
    }
}

impl PreflightStep for HarnessIdentityStep {
    fn name<'a>(&'a self) -> &'a NameToken {
        &self.name
    }

    fn run(
        &self,
        ctx: Arc<ResolveContext>,
    ) -> BoxFuture<'static, Result<StepReport, PreflightError>> {
        // BORROW: `Arc::clone` moves a share of the service into the future
        let images = Arc::clone(&self.images);
        // BORROW: `.clone()` moves the requirement into the future
        let supported = self.supported.clone();
        // BORROW: `.clone()` moves the step name into the future
        let step = self.name.clone();
        Box::pin(async move {
            let request: HarnessRequest = read(&ctx, paths::REQUEST_HARNESS)?;
            let image: String = read(&ctx, paths::ISOLATION_IMAGE)?;
            let image = ImageRef {
                id: ImageId(image),
                harness_version: None,
            };
            let version = images
                .harness_version(&image)
                .await
                .map_err(|e| failed(e.to_string()))?;
            if !supported.matches(&version) {
                return Err(failed(format!(
                    "{name} {version} is outside the versions the driver supports ({supported})",
                    name = request.name
                )));
            }
            if let Some(wanted) = &request.version
                && !wanted.matches(&version)
            {
                return Err(failed(format!(
                    "{name} {version} is outside the version the request asks for ({wanted})",
                    name = request.name
                )));
            }
            let identity = HarnessIdentity::new(request.name, version);
            Ok(StepReport::new(step).derive(path_of(paths::HARNESS)?, json_of(&identity)?))
        })
    }
}

/// Derives `treatment`: the name, and the commit a tag resolves to in the checkout the treatment's
/// `source` names, recording that source as where the value was read from, and the pin of its
/// skill tree at `skills.<name>`.
///
/// This is the shim of the retired `[treatment]` form (see [`legacy`]): the treatment becomes a
/// reference at `skills.<name>` and is pinned by the same [`PinStore`] as every reference. A
/// treatment that names no source is refused, and so is one whose pinned commit holds no skill
/// tree. A treatment with neither tag nor commit pins nothing, as before. `manifest_v2` deletes
/// this step.
pub struct TreatmentIdentityStep {
    name: NameToken,
    pins: Arc<PinStore>,
    skills: SkillTree,
}

impl TreatmentIdentityStep {
    /// A step that pins through a store of its own, running git in `supervisor`, and checks the
    /// skill tree at the pinned commit as `skills` lays it out.
    ///
    /// # Errors
    /// [`FormatError`] when the step name is not a name token.
    pub fn new(supervisor: Arc<Supervisor>, skills: SkillTree) -> Result<Self, FormatError> {
        Ok(Self {
            name: NameToken::from_str("treatment_identity@1")?,
            pins: Arc::new(PinStore::new(supervisor)),
            skills,
        })
    }

    /// The step, pinning through `pins` so its extraction is shared with the other readers.
    #[must_use]
    pub fn with_pins(mut self, pins: Arc<PinStore>) -> Self {
        self.pins = pins;
        self
    }
}

impl PreflightStep for TreatmentIdentityStep {
    fn name<'a>(&'a self) -> &'a NameToken {
        &self.name
    }

    fn run(
        &self,
        ctx: Arc<ResolveContext>,
    ) -> BoxFuture<'static, Result<StepReport, PreflightError>> {
        // BORROW: `Arc::clone` moves a share of the store into the future
        let pins = Arc::clone(&self.pins);
        let skills = self.skills;
        // BORROW: `.clone()` moves the step name into the future
        let step = self.name.clone();
        Box::pin(async move {
            let spec: TreatmentSpec = read(&ctx, paths::REQUEST_TREATMENT)?;
            let mut treatment = spec.reference();
            let (skills_path, reference) = legacy::reference_of(&spec, skills)?;
            let source = reference.source.clone(); // BORROW: the report owns the source
            let mut report = StepReport::new(step);
            if reference.tag.is_some() || reference.commit.is_some() {
                let pinned = pins.pin(&reference).await.map_err(PreflightError::from)?;
                treatment.commit.clone_from(&pinned.pin().commit);
                report = report.derive_from(
                    skills_path,
                    json_of(pinned.pin())?,
                    source.clone(), // BORROW: the report owns the source
                );
                if !pinned.root().join("SKILL.md").is_file() {
                    report = report.check(CheckResult::new(
                        NameToken::from_str("skill_tree@1").map_err(|e| failed(e.to_string()))?, // BORROW: .to_string() gives owned text
                        false,
                        format!(
                            "the pinned commit of {source} holds no skill tree at `{}`: it has no SKILL.md",
                            reference.path.as_ref().map_or_else(String::new, ToString::to_string)
                        ),
                    ));
                }
            }
            Ok(report.derive_from(path_of(paths::TREATMENT)?, json_of(&treatment)?, source))
        })
    }
}
