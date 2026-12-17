//! The identity step: the harness that drives the agent.
//!
//! The identity is a typed root. It comes from the setting `request.harness`, which a cell never
//! holds, and enters the cell only through the value the step derives at `harness`.

use std::str::FromStr;
use std::sync::Arc;

use candler_schemas::execution::{HarnessIdentity, HarnessRequest};
use candler_schemas::primitives::{FieldPath, FormatError, NameToken};
use candler_schemas::values::JsonValue;
use futures::future::BoxFuture;

use crate::isolation::image::ImageService;
use crate::isolation::model::{ImageId, ImageRef};
use crate::resolve::preflight::{PreflightError, PreflightStep, ResolveContext, StepReport};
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
pub(crate) struct HarnessIdentityStep {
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
    pub(crate) fn new(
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
