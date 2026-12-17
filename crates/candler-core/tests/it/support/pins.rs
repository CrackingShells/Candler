//! Resolves the references of an experiment file the way `candler run` does, for the guards that
//! plan or run over a file that holds one: the pin step over each tuple of reference-factor
//! levels, through one store, and the result laid over a base resolution that holds the facts.

use std::path::Path;
use std::sync::Arc;

use candler_core::experiment::inputs::InputFiles;
use candler_core::isolation::image::{
    BuildSetting, ImageError, ImageService, LockDigest, LockRequest,
};
use candler_core::isolation::model::{ImageId, ImageRef};
use candler_core::resolve::config::{Config, ConfigEnv};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::{ResolveError, Resolver};
use candler_core::resolve::reference::PinStore;
use candler_core::resolve::steps::egress::HostPort;
use candler_core::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep};
use candler_core::resolve::steps::{M2bServices, register_m2b_steps};
use candler_core::runner::references::{Resolved, resolve_each};
use candler_core::supervise::{EventSink, Supervisor};
use candler_schemas::execution::InputEntry;
use candler_schemas::execution::{ExperimentFile, ReferencePin};
use candler_schemas::primitives::{Digest, FieldPath, RelPath};
use candler_schemas::values::JsonValue;
use candler_test_core::fakes::events::Silent;
use futures::future::BoxFuture;
use std::str::FromStr as _;

/// The resolutions of `file`, one for each tuple of its reference-factor levels, each `base` with
/// the pins and the sources of that tuple's references. `truth` is scanned as `ground_truth@1`
/// scans the pins.
///
/// # Errors
/// The [`ResolveError`] of the first tuple that is refused.
pub async fn resolve_references(
    file: &ExperimentFile,
    dir: &Path,
    store: &Arc<PinStore>,
    base: &Resolution,
    truth: Option<GroundTruth>,
) -> Result<Vec<Resolved>, ResolveError> {
    let config = Arc::new(Config::load(dir, &ConfigEnv::default()).expect("a config"));
    let resolver = production(
        config,
        store,
        Arc::new(StubImages),
        truth.unwrap_or_default(),
        false,
    );
    let harness = (
        FieldPath::from_str("request.harness").expect("a field path"),
        JsonValue::new(serde_json::to_value(file.harness()).expect("JSON")).expect("a JSON value"),
    );
    let fixed = FileValues::new(
        file.fixed()
            .iter()
            .map(|(path, value)| (path.clone(), value.clone())) // BORROW: the input owns its paths and values
            .chain([harness])
            .collect(),
    )
    .relative_to(dir)?;
    let input = ResolveInput::new(Vec::new()).file(fixed);
    let mut each = resolve_each(file, dir, &resolver, &input).await?;
    for held in &mut each {
        let mut merged = base.clone();
        for value in &held.resolution.values {
            let pinned = value.value().is_some_and(|json| {
                serde_json::from_value::<ReferencePin>(json.as_value().clone()).is_ok() // BORROW: .clone() hands the JSON to the deserializer
            });
            if pinned {
                merged.values.push(value.clone()); // BORROW: the base owns the pin
                merged.sources.extend(
                    held.resolution
                        .sources
                        .iter()
                        .filter(|entry| entry.path() == value.path())
                        .cloned(), // BORROW: the base owns the source
                );
            }
        }
        held.resolution = merged;
    }
    Ok(each)
}

/// The ground truth of one evaluator-only file, `gt.txt` of the input `truth`, whose bytes have
/// `digest`: what `from_inputs` makes of that input, as `candler run` does.
#[must_use]
pub fn ground_truth(digest: Digest) -> GroundTruth {
    GroundTruth::from_inputs(&[InputFiles {
        kind: "truth".to_owned(),
        evaluator: true,
        entries: vec![InputEntry::new(
            RelPath::from_str("gt.txt").expect("a path"),
            digest,
        )],
    }])
}

/// What the resolver makes of `input` with no step registered: the six layers laid out and the
/// highest layer of each path picked, with the source of each value. The resolver is the entry
/// point; the layering behind it is private.
///
/// # Errors
/// The [`ResolveError`] of the layering, such as an `env` entry given outside the `[env]` table.
pub fn layers(config: &Config, input: ResolveInput) -> Result<Resolution, ResolveError> {
    futures::executor::block_on(Resolver::new(Arc::new(config.clone())).resolve(input))
}

/// The allowlist of `host:port` entries as written, already sorted and without duplicates: data,
/// not what `isolation.egress` is settled to; the sort and the duplicates are the parse guard's.
///
/// # Panics
/// On an entry that is not `host:port`.
#[must_use]
pub fn hostports(entries: &[&str]) -> Vec<HostPort> {
    entries
        .iter()
        .map(|entry| {
            let (host, port) = entry.split_once(':').expect("a host:port entry");
            HostPort {
                host: host.to_owned(),
                port: port.parse().expect("a port"),
            }
        })
        .collect()
}

/// An empty pin store whose git calls report to no job.
#[must_use]
pub fn fresh_pins() -> Arc<PinStore> {
    // TRAIT_OBJECT: the supervisor reports to no job
    let sink: Arc<dyn EventSink> = Arc::new(Silent);
    Arc::new(PinStore::new(Arc::new(Supervisor::new(sink))))
}

/// An image service that answers every request with one image and the harness version `2.1.311`.
pub struct StubImages;

impl ImageService for StubImages {
    fn lock<'a>(&'a self, _request: &'a LockRequest) -> BoxFuture<'a, Result<Vec<u8>, ImageError>> {
        Box::pin(async { Ok(b"lock".to_vec()) })
    }

    fn ensure<'a>(
        &'a self,
        _lock: &'a LockDigest,
        _setting: &'a BuildSetting,
    ) -> BoxFuture<'a, Result<ImageRef, ImageError>> {
        Box::pin(async {
            Ok(ImageRef {
                id: ImageId(format!("sha256:{}", "7".repeat(64))),
                harness_version: None,
            })
        })
    }

    fn harness_version<'a>(
        &'a self,
        _image: &'a ImageRef,
    ) -> BoxFuture<'a, Result<semver::Version, ImageError>> {
        Box::pin(async { Ok(semver::Version::new(2, 1, 311)) })
    }
}

/// The steps `candler run` registers (`register_m2b_steps`) on a resolver over `config`, with
/// `images` as the image service, a ground truth that is `truth`, and a harness driver that does,
/// or does not, run sessions. A guard of one step reads only that step's report from the
/// resolution; the other steps run over the same cell and are expected to pass it.
///
/// # Panics
/// When a step cannot be registered.
#[must_use]
pub fn production(
    config: Arc<Config>,
    pins: &Arc<PinStore>,
    images: Arc<dyn ImageService>,
    truth: GroundTruth,
    session_capable: bool,
) -> Resolver {
    let services = M2bServices {
        supervisor: Arc::new(Supervisor::new(Arc::new(Silent))),
        pins: Arc::clone(pins),
        images,
        harness_supported: semver::VersionReq::STAR,
        session_capable,
    };
    let gate = GroundTruthStep::new(truth, Arc::clone(pins)).expect("a step");
    register_m2b_steps(Resolver::new(config), &services, gate).expect("registers")
}

/// The value of `request.harness` for a cell that runs Claude Code: the other steps of the
/// registration read it, whatever the step a guard is about.
#[must_use]
pub fn claude_code() -> (FieldPath, JsonValue) {
    (
        FieldPath::from_str("request.harness").expect("a field path"),
        JsonValue::new(serde_json::json!({"name": "claude-code"})).expect("a JSON value"),
    )
}
