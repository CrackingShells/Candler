//! The image the agent runs in: built from the lock, found by id, and read for the version of its
//! harness and the packages an experiment names.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use candler_harness::driver::HarnessDriver;
use futures::future::BoxFuture;
use rustix::fs::{FlockOperation, flock};
use sha2::Digest as _;

use super::control::{ControlNetwork, ControlSpec, outcome};
use super::docker::{ClientEnv, DockerCli, DockerError};
use super::driver::DockerDriver;
use super::hardening::HardLimits;
use super::layout;
use super::model::{BuildRequest, ImageId, ImageInfo, ImageRef, Labels, LayerDigest};
use crate::supervise::Supervisor;
use crate::tree::{BuildContext, Listing};

/// The seconds the entrypoint `timeout` gives the harness's version probe inside the control
/// container.
const PROBE_SECONDS: &str = "10";

/// The home of a control container's harness: a directory of the `/tmp` tmpfs, the one place the
/// read-only root leaves writable.
const PROBE_HOME: &str = "/tmp/home";

/// The tmpfs of a control container, as `docker run --tmpfs` takes it.
const PROBE_TMPFS: &str = "/tmp:rw,noexec,nosuid,size=64m";

/// How long the docker client of a control call may run before the supervisor ends it.
const CONTROL_DEADLINE: Duration = Duration::from_secs(60);

/// The most bytes of the probe's output that are read.
const PROBE_OUTPUT_LIMIT: usize = 4 * 1024;

/// The repository of the base image.
const BASE_REPO: &str = "candler-base";

/// The repository of the gateway's sidecar images.
const SIDECAR_REPO: &str = "candler-gateway";

/// The repository of the env images.
const ENV_REPO: &str = "candler-env";

/// The label of an env image that holds the hex digest of its lock.
const LOCK_LABEL: &str = "candler.lock";

/// The label of the base image that holds the version of the harness it carries.
pub(crate) const HARNESS_VERSION_LABEL: &str = "candler.cc_version";

/// The repository of the images that carry an experiment's own layer.
const EXT_REPO: &str = "candler-ext";

/// Where the lock sources are mounted inside the compile container.
const SOURCE_MOUNT: &str = "/lock-src";

/// The seconds the entrypoint `timeout` gives the lock compile.
const COMPILE_SECONDS: &str = "300";

/// How long the docker client of the compile may run before the supervisor ends it.
const LOCK_DEADLINE: Duration = Duration::from_secs(360);

/// The most bytes of the compile's output that are read.
const LOCK_OUTPUT_LIMIT: usize = 4 * 1024 * 1024;

/// The build argument of the env Dockerfile that names its base.
const BASE_ARG: &str = "BASE";

/// The build argument of the env Dockerfile that lists the file names deleted from the env,
/// separated by spaces.
const PRUNE_ARG: &str = "PRUNE";

/// How many hex digits of the source digest tag the base image.
const SOURCE_DIGITS: usize = 12;

/// The files of the env build context that come from the env assets.
const ENV_SOURCES: [&str; 2] = ["Dockerfile", ".dockerignore"];

/// Numbers the record directories of control calls within one process.
static CONTROL_CALLS: AtomicU64 = AtomicU64::new(0);

/// Where the image sources are and where the store keeps the image locks and control records.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImageAssets {
    /// The build context of `candler-base`: `candler-core/assets/docker/base`.
    pub base_context: PathBuf,
    /// The build context of `candler-env`: `candler-core/assets/docker/env`.
    pub env_context: PathBuf,
    /// The store root; image locks and control records live under its `images` directory.
    pub store_root: PathBuf,
}

/// Builds and reads the images of a job through the docker CLI.
pub struct DockerImageService {
    sup: Arc<Supervisor>,
    // TRAIT_OBJECT: the driver is the real CLI in production and a fake in tests
    docker: Arc<dyn DockerDriver>,
    // TRAIT_OBJECT: the harness driver names the version probe and parses its output
    harness: Arc<dyn HarnessDriver>,
    assets: ImageAssets,
    binary: PathBuf,
    env: ClientEnv,
}

impl DockerImageService {
    /// A service over the docker client `cli`; control containers are run through `sup` with the
    /// client's binary and `env`. The version of the image's harness is read with `harness`'s
    /// version probe and parse.
    #[must_use]
    // TRAIT_OBJECT: the harness driver is the binary's choice, or a fake in tests
    pub fn new(
        sup: Arc<Supervisor>,
        cli: DockerCli,
        env: ClientEnv,
        assets: ImageAssets,
        harness: Arc<dyn HarnessDriver>,
    ) -> Self {
        // BORROW: .to_path_buf() keeps the client's binary for the control calls
        let binary = cli.binary().to_path_buf();
        Self {
            sup,
            docker: Arc::new(cli),
            harness,
            assets,
            binary,
            env,
        }
    }

    /// The base image, built from the base context when docker does not hold it under its
    /// content tag: the image every env layer and every session control starts from.
    ///
    /// # Errors
    /// [`ImageError::Build`] when the base sources cannot be read or the build fails.
    pub async fn base(&self) -> Result<ImageRef, ImageError> {
        let base = self.ensure_base().await?;
        Ok(ImageRef {
            id: base.id,
            harness_version: None,
        })
    }

    /// Runs the harness's version probe in a control container of `image` and parses its output
    /// with the harness driver. An error names the harness.
    async fn read_version(&self, image: &ImageRef) -> Result<semver::Version, ImageError> {
        let records = layout::control_dir(&self.assets.store_root).join(format!(
            "{}-{}",
            std::process::id(),
            CONTROL_CALLS.fetch_add(1, Ordering::Relaxed)
        ));
        tokio::fs::create_dir_all(&records)
            .await
            .map_err(|source| unreadable(&format!("cannot create the record dir: {source}")))?;
        let outcome = self.probe(image, &records).await;
        // The record dir is this call's own and holds only this call's record.
        let _ = tokio::fs::remove_dir_all(&records).await;
        outcome.map_err(|error| {
            if let ImageError::VersionUnreadable { detail } = &error {
                let probe = self.harness.version_probe();
                unreadable(&format!(
                    "{} (probe `{}`): {detail}",
                    self.harness.id(),
                    probe.argv().join(" ")
                ))
            } else {
                error
            }
        })
    }

    /// Takes the exclusive lock of the image `tag`, waiting for its holder. The lock is held for
    /// as long as the returned file lives.
    async fn lock_tag(&self, tag: &str) -> Result<File, ImageError> {
        let path = layout::image_lock_path(&self.assets.store_root, tag);
        let held = tokio::task::spawn_blocking(move || -> Result<File, std::io::Error> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&path)?;
            flock(&file, FlockOperation::LockExclusive).map_err(std::io::Error::from)?;
            Ok(file)
        })
        .await
        .map_err(|error| build_failed(&format!("the lock task ended: {error}")))?;
        held.map_err(|error| build_failed(&format!("cannot lock the image: {error}")))
    }

    /// The base image: built once per digest of its sources, under the lock of its tag.
    async fn ensure_base(&self) -> Result<BaseImage, ImageError> {
        // BORROW: .clone() moves the context into the blocking task
        let sources = off_thread(context_digest, self.assets.base_context.clone(), "base").await?;
        let build_args = self.harness.base_image().build_args;
        let tag = base_tag_of(sources.as_str(), &build_args); // BORROW: explicit .as_str()
        let _guard = self.lock_tag(&tag).await?;
        let found = self
            .docker
            .image_inspect(&tag)
            .await
            .map_err(|error| docker_failed(&error))?;
        let info = if let Some(info) = found {
            info
        } else {
            let request = BuildRequest {
                // BORROW: .clone() keeps the context in the service
                context: self.assets.base_context.clone(),
                // BORROW: .clone() keeps the tag for the pin
                tag: tag.clone(),
                build_args,
                labels: Labels::new(),
            };
            self.docker
                .build(&request)
                .await
                .map_err(|error| docker_failed(&error))?
        };
        Ok(BaseImage {
            tag,
            id: info.id,
            layers: info.layers,
        })
    }

    /// The image `tag` over `parent`, built once under the lock of its tag: an image already
    /// there that starts with the parent's layers is used, any other is built again. The flag says
    /// whether a build ran.
    async fn ensure_layer(
        &self,
        tag: &str,
        key: &str,
        parent: &BaseImage,
        layer: Layer<'_>,
        labels: &Labels,
    ) -> Result<(ImageInfo, bool), ImageError> {
        let _guard = self.lock_tag(tag).await?;
        let found = self
            .docker
            .image_inspect(tag)
            .await
            .map_err(|error| docker_failed(&error))?;
        if let Some(info) = found.filter(|info| rootfs_prefix(&parent.layers, &info.layers)) {
            return Ok((info, false));
        }
        let context = self
            .assets
            .store_root
            .join("images")
            .join(format!("ctx-{key}"));
        let extra_args = layer.build_args();
        let staged = self.stage_context(&context, layer).await;
        let built = match staged {
            Ok(()) => {
                self.build_layer(&context, tag, labels, parent, &extra_args)
                    .await
            }
            Err(error) => Err(error),
        };
        // The context is this build's own, under the lock of its tag.
        let _ = tokio::fs::remove_dir_all(&context).await;
        Ok((built?, true))
    }

    /// Writes the build context of `layer` into `context`.
    async fn stage_context(&self, context: &Path, layer: Layer<'_>) -> Result<(), ImageError> {
        let failed = |error: std::io::Error| {
            build_failed(&format!("cannot stage the build context: {error}"))
        };
        let _ = tokio::fs::remove_dir_all(context).await;
        tokio::fs::create_dir_all(context).await.map_err(failed)?;
        match layer {
            Layer::Env(setting) => {
                for name in ENV_SOURCES {
                    tokio::fs::copy(self.assets.env_context.join(name), context.join(name))
                        .await
                        .map_err(failed)?;
                }
                tokio::fs::write(context.join("requirements.lock"), &setting.lock)
                    .await
                    .map_err(failed)
            }
            Layer::Extension(extension, listing) => {
                // BORROW: .clone() moves the listing into the blocking task
                let listing = listing.clone();
                // BORROW: .clone() moves the paths into the blocking task
                let dockerfile = extension.dockerfile.clone();
                // BORROW: .to_path_buf() moves the path into the blocking task
                let to = context.to_path_buf();
                tokio::task::spawn_blocking(move || -> Result<(), std::io::Error> {
                    listing.stage(&to)?;
                    std::fs::copy(&dockerfile, to.join("Dockerfile")).map(|_| ())
                })
                .await
                .map_err(|error| build_failed(&format!("the staging task ended: {error}")))?
                .map_err(failed)
            }
        }
    }

    /// Builds `tag` over `parent`: pinned by id when docker takes the pinned form, by tag
    /// otherwise; either way the result must start with the parent's layers.
    async fn build_layer(
        &self,
        context: &Path,
        tag: &str,
        labels: &Labels,
        parent: &BaseImage,
        extra_args: &[(String, String)],
    ) -> Result<ImageInfo, ImageError> {
        let request = |from: String| BuildRequest {
            // BORROW: .to_path_buf() keeps the context in the request
            context: context.to_path_buf(),
            // BORROW: .to_owned() keeps the tag in the request
            tag: tag.to_owned(),
            build_args: std::iter::once((BASE_ARG.to_owned(), from)) // BORROW: owned argument name
                .chain(extra_args.iter().cloned()) // BORROW: the request owns its arguments
                .collect(),
            // BORROW: .clone() keeps the labels in the request
            labels: labels.clone(),
        };
        let pinned = request(format!("{}@{}", parent.tag, parent.id.0));
        let info = if let Ok(info) = self.docker.build(&pinned).await {
            info
        } else {
            // BORROW: .clone() keeps the tag in the parent
            let by_tag = request(parent.tag.clone());
            self.docker
                .build(&by_tag)
                .await
                .map_err(|error| docker_failed(&error))?
        };
        if !rootfs_prefix(&parent.layers, &info.layers) {
            return Err(build_failed(
                "the image does not start with the layers of its parent",
            ));
        }
        Ok(info)
    }

    async fn ensure_image(
        &self,
        lock: &LockDigest,
        setting: &BuildSetting,
    ) -> Result<ImageRef, ImageError> {
        let hex = hex_of(&sha2::Sha256::digest(&setting.lock));
        // BORROW: explicit .as_str() instead of Deref coercion
        let given = lock.0.strip_prefix("sha256:").unwrap_or(lock.0.as_str());
        if !given.eq_ignore_ascii_case(&hex) {
            return Err(ImageError::LockMismatch);
        }
        if !setting
            .prune
            .iter()
            .all(|name| candler_schemas::primitives::plain_segment(name))
        {
            return Err(build_failed(
                "a prune name has characters the build refuses",
            ));
        }
        let base = self.ensure_base().await?;
        // BORROW: .clone() moves the context into the blocking task
        let sources = off_thread(env_digest, self.assets.env_context.clone(), "env").await?;
        let key = env_key(&hex, &setting.prune, &base.tag, &sources);
        let labels = Labels::new().with(LOCK_LABEL, &hex);
        let env_tag = format!("{ENV_REPO}:{key}");
        let (mut info, mut built) = self
            .ensure_layer(&env_tag, &key, &base, Layer::Env(setting), &labels)
            .await?;
        if let Some(extension) = &setting.extension {
            let env = BaseImage {
                tag: env_tag,
                // BORROW: .clone() keeps the env id for the extension's digest
                id: info.id.clone(),
                layers: info.layers,
            };
            // BORROW: .clone() moves the extension into the blocking task
            let sources = extension.clone();
            // BORROW: .clone() moves the id into the blocking task
            let env_id = env.id.clone();
            let (digest, listing) =
                tokio::task::spawn_blocking(move || extension_digest(&env_id, &sources))
                    .await
                    .map_err(|error| build_failed(&format!("the digest task ended: {error}")))?
                    .map_err(|error| {
                        build_failed(&format!("cannot read the extension sources: {error}"))
                    })?;
            let tag = format!("{EXT_REPO}:{digest}");
            let (made, ran) = self
                .ensure_layer(
                    &tag,
                    &digest,
                    &env,
                    Layer::Extension(extension, &listing),
                    &labels,
                )
                .await?;
            info = made;
            built = built || ran;
        }
        let label = label_version(&info, &self.harness.id().to_string())?;
        let image = ImageRef {
            id: info.id,
            // BORROW: .clone() keeps the label version to compare with the binary
            harness_version: Some(label.clone()),
        };
        if built {
            let binary = self.read_version(&image).await?;
            if binary != label {
                return Err(ImageError::VersionMismatch {
                    harness: self.harness.id().to_string(),
                    label: label.to_string(),
                    binary: binary.to_string(),
                });
            }
        }
        Ok(image)
    }

    /// Compiles the lock of `request` in a control container of the base image, the one control
    /// call that has a network. A request without sources has the empty lock, and nothing runs.
    async fn compile_lock(&self, request: &LockRequest) -> Result<Vec<u8>, ImageError> {
        if request.sources.is_empty() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for source in &request.sources {
            if !source_name_ok(&source.name) {
                return Err(build_failed(
                    "a lock source has a name the compiler refuses",
                ));
            }
            // BORROW: .clone() keeps the name for the compiler's argv
            names.push(source.name.clone());
        }
        let base = self.ensure_base().await?;
        let control = layout::control_dir(&self.assets.store_root);
        let call = format!(
            "{}-{}",
            std::process::id(),
            CONTROL_CALLS.fetch_add(1, Ordering::Relaxed)
        );
        let records = control.join(&call);
        let sources = control.join(format!("{call}-src"));
        let staged = self.stage_sources(&records, &sources, request).await;
        let outcome = match staged {
            Ok(()) => self.compile(&base.id, &records, &sources, &names).await,
            Err(error) => Err(error),
        };
        // Both directories are this call's own.
        let _ = tokio::fs::remove_dir_all(&records).await;
        let _ = tokio::fs::remove_dir_all(&sources).await;
        outcome
    }

    async fn stage_sources(
        &self,
        records: &Path,
        sources: &Path,
        request: &LockRequest,
    ) -> Result<(), ImageError> {
        let failed = |error: std::io::Error| {
            build_failed(&format!("cannot stage the lock sources: {error}"))
        };
        tokio::fs::create_dir_all(records).await.map_err(failed)?;
        tokio::fs::create_dir_all(sources).await.map_err(failed)?;
        for source in &request.sources {
            tokio::fs::write(sources.join(&source.name), &source.bytes)
                .await
                .map_err(failed)?;
        }
        Ok(())
    }

    async fn compile(
        &self,
        image: &ImageId,
        records: &Path,
        sources: &Path,
        names: &[String],
    ) -> Result<Vec<u8>, ImageError> {
        let cli = self.control_client(records);
        let captured = cli
            .control(
                &compile_spec(image, sources, names),
                LOCK_DEADLINE,
                LOCK_OUTPUT_LIMIT,
            )
            .await
            .map_err(|error| build_failed(&format!("the compile cannot run: {error}")))?;
        outcome(captured)
            .map_err(|error| build_failed(&format!("the compile: {}", detail_of(&error))))
    }

    /// A docker client for the control call whose record dir is `records`.
    fn control_client(&self, records: &Path) -> DockerCli {
        DockerCli::with_binary(
            Arc::clone(&self.sup),
            self.binary.clone(),   // BORROW: the client owns its binary path
            self.env.clone(),      // BORROW: the client owns its environment
            records.to_path_buf(), // BORROW: the client owns its record dir
        )
    }

    async fn probe(
        &self,
        image: &ImageRef,
        records: &std::path::Path,
    ) -> Result<semver::Version, ImageError> {
        let probe = self.harness.version_probe();
        if !probe.env_overlay().is_empty() || probe.cwd().is_some() {
            return Err(unreadable(
                "the version probe sets an environment or a directory, which a control container cannot honour",
            ));
        }
        let env = probe_env(self.harness.as_ref());
        let spec = probe_spec(image, &env, probe.argv());
        let stdout = control_output(&self.control_client(records), &spec).await?;
        self.harness
            .parse_version(&stdout)
            .map_err(|error| unreadable(&error.to_string()))
    }
}

/// Runs the control container `spec` through `cli` and returns what it printed.
async fn control_output(cli: &DockerCli, spec: &ControlSpec) -> Result<Vec<u8>, ImageError> {
    let captured = cli
        .control(spec, CONTROL_DEADLINE, PROBE_OUTPUT_LIMIT)
        .await
        .map_err(|error| unreadable(&format!("the probe cannot run: {error}")))?;
    outcome(captured).map_err(|error| unreadable(&format!("the probe: {}", detail_of(&error))))
}

/// What an env image holds of one import package: the distribution that provides it and its
/// version. One distribution gives a string each; any other count gives a list each, in step.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PackageReading {
    /// The distribution name or names.
    pub distribution: serde_json::Value,
    /// The version or versions, in the order of the distributions.
    pub version: serde_json::Value,
}

/// The readings of an image, by import package name.
pub type PackageReadings = BTreeMap<String, PackageReading>;

/// Whether `name` is an import package name the experiment may record: a lower-case letter, then
/// lower-case letters, digits or `_`. The name becomes a field-path segment, so it must be one;
/// it holds no `-`, which a segment may, because the package index reads `-` and `_` as one name.
#[must_use]
pub(crate) fn package_name_ok(name: &str) -> bool {
    !name.contains(['.', '-']) && candler_schemas::primitives::is_field_path(name)
}

/// Reads the distribution and version of named import packages in an image, in one control
/// container, by running a script over the image's installed distributions.
pub(crate) struct PackageProbe {
    sup: Arc<Supervisor>,
    binary: PathBuf,
    env: ClientEnv,
    store_root: PathBuf,
    names: Vec<String>,
}

impl PackageProbe {
    /// A probe of the import packages `names` that runs control containers through `sup` with
    /// the docker client at `binary`, under the control directory of the store at `store_root`.
    #[must_use]
    pub const fn new(
        sup: Arc<Supervisor>,
        binary: PathBuf,
        env: ClientEnv,
        store_root: PathBuf,
        names: Vec<String>,
    ) -> Self {
        Self {
            sup,
            binary,
            env,
            store_root,
            names,
        }
    }

    /// Runs the probe script in `image` and reads what it prints.
    ///
    /// # Errors
    /// [`ImageError::VersionUnreadable`] when a name is not a package name, when the container
    /// cannot run, or when it prints anything but an object of lists of
    /// `[distribution, version]` pairs, one list per name.
    pub async fn read(&self, image: &ImageRef) -> Result<PackageReadings, ImageError> {
        if !self.names.iter().all(|name| package_name_ok(name)) {
            return Err(unreadable("a package name is not a plain import name"));
        }
        let script = package_script(&self.names)?;
        let records = layout::control_dir(&self.store_root).join(format!(
            "{}-{}",
            std::process::id(),
            CONTROL_CALLS.fetch_add(1, Ordering::Relaxed)
        ));
        tokio::fs::create_dir_all(&records)
            .await
            .map_err(|source| unreadable(&format!("cannot create the record dir: {source}")))?;
        let cli = DockerCli::with_binary(
            Arc::clone(&self.sup),
            self.binary.clone(), // BORROW: the client owns its binary path
            self.env.clone(),    // BORROW: the client owns its environment
            records.clone(),     // BORROW: the client owns its record dir
        );
        // BORROW: the script text is passed to the container as one argument
        let spec = timeout_spec(
            image,
            &[],
            &[PROBE_SECONDS, "python", "-c", script.as_str()],
        );
        let outcome = control_output(&cli, &spec).await;
        // The record dir is this call's own and holds only this call's record.
        let _ = tokio::fs::remove_dir_all(&records).await;
        let text = String::from_utf8(outcome?)
            .map_err(|_| unreadable("the package probe output is not text"))?;
        // BORROW: explicit .as_str() instead of Deref coercion
        parse_packages(text.as_str())
    }
}

/// The script that prints, for each import package of `names`, the distributions providing it
/// with their versions as JSON pairs.
fn package_script(names: &[String]) -> Result<String, ImageError> {
    let list = serde_json::to_string(names)
        .map_err(|_| unreadable("the package names cannot be written"))?;
    Ok(format!(
        "import importlib.metadata as m, json\n\
owners = m.packages_distributions()\n\
print(json.dumps({{n: [[d, m.version(d)] for d in owners.get(n) or []] for n in {list}}}))\n"
    ))
}

/// Reads the output of the package probe script.
///
/// # Errors
/// [`ImageError::VersionUnreadable`] for anything but a JSON object of lists of string pairs.
pub(crate) fn parse_packages(output: &str) -> Result<PackageReadings, ImageError> {
    let bad = || {
        unreadable("the package probe output is not an object of lists of [distribution, version]")
    };
    let found: BTreeMap<String, Vec<(String, String)>> =
        serde_json::from_str(output.trim()).map_err(|_| bad())?;
    Ok(found
        .into_iter()
        .map(|(name, pairs)| (name, reading_of(pairs)))
        .collect())
}

/// The reading of one package from its `(distribution, version)` pairs.
fn reading_of(pairs: Vec<(String, String)>) -> PackageReading {
    if let [(name, version)] = pairs.as_slice() {
        return PackageReading {
            // BORROW: .clone() gives the reading its own strings
            distribution: serde_json::Value::String(name.clone()),
            // BORROW: .clone() gives the reading its own strings
            version: serde_json::Value::String(version.clone()),
        };
    }
    let (names, versions): (Vec<_>, Vec<_>) = pairs
        .into_iter()
        .map(|(name, version)| {
            (
                serde_json::Value::String(name),
                serde_json::Value::String(version),
            )
        })
        .unzip();
    PackageReading {
        distribution: serde_json::Value::Array(names),
        version: serde_json::Value::Array(versions),
    }
}

impl ImageService for DockerImageService {
    fn lock<'a>(&'a self, request: &'a LockRequest) -> BoxFuture<'a, Result<Vec<u8>, ImageError>> {
        Box::pin(self.compile_lock(request))
    }

    fn ensure<'a>(
        &'a self,
        lock: &'a LockDigest,
        setting: &'a BuildSetting,
    ) -> BoxFuture<'a, Result<ImageRef, ImageError>> {
        Box::pin(self.ensure_image(lock, setting))
    }

    fn harness_version<'a>(
        &'a self,
        image: &'a ImageRef,
    ) -> BoxFuture<'a, Result<semver::Version, ImageError>> {
        Box::pin(self.read_version(image))
    }
}

impl Layer<'_> {
    /// The build arguments the layer adds to its base: the env layer's prune list, when it has one.
    fn build_args(&self) -> Vec<(String, String)> {
        match self {
            Self::Env(setting) if !setting.prune.is_empty() => {
                // BORROW: .to_owned() makes the argument name the request owns
                vec![(PRUNE_ARG.to_owned(), setting.prune.join(" "))]
            }
            Self::Env(_) | Self::Extension(..) => Vec::new(),
        }
    }
}

/// The key of an env image: the lock's hex digest, or the sha256 of it followed by a NUL and each
/// distinct prune name in order when something is pruned, then `-` and the base image's tag
/// without its repository (`src-<digits of the base sources' digest>`), then `-env-` and
/// `env_sources`, the digits of the digest of the [`ENV_SOURCES`]. Both follow their content, so
/// two bases, or two edits of the env sources, on one lock give two env images.
fn env_key(lock_hex: &str, prune: &[String], base_tag: &str, env_sources: &str) -> String {
    let base = base_tag.rsplit_once(':').map_or(base_tag, |(_, tag)| tag);
    let mut names: Vec<&str> = prune.iter().map(String::as_str).collect();
    names.sort_unstable();
    names.dedup();
    if names.is_empty() {
        return format!("{lock_hex}-{base}-env-{env_sources}");
    }
    let mut hasher = sha2::Sha256::new();
    hasher.update(lock_hex.as_bytes());
    for name in names {
        hasher.update([0_u8]);
        hasher.update(name.as_bytes());
    }
    format!("{}-{base}-env-{env_sources}", hex_of(&hasher.finalize()))
}

/// What a layer image is built from.
enum Layer<'a> {
    /// The env layer: the env Dockerfile and the lock.
    Env(&'a BuildSetting),
    /// The experiment's own Dockerfile and the listing of its context.
    Extension(&'a Extension, &'a Listing),
}

/// The image a layer is built on.
struct BaseImage {
    tag: String,
    id: ImageId,
    layers: Vec<LayerDigest>,
}

/// Whether `env` starts with every layer of `base`: the env image is built on that base.
#[must_use]
pub(crate) fn rootfs_prefix(base: &[LayerDigest], env: &[LayerDigest]) -> bool {
    !base.is_empty() && env.starts_with(base)
}

fn build_failed(detail: &str) -> ImageError {
    ImageError::Build {
        // BORROW: .to_owned() keeps the description in the error
        detail: detail.to_owned(),
    }
}

/// What a failed control container's error says, without docker's own prefix.
fn detail_of(error: &DockerError) -> String {
    if let DockerError::Failed { detail } = error {
        detail.clone() // BORROW: the message owns its text
    } else {
        error.to_string()
    }
}

fn docker_failed(error: &DockerError) -> ImageError {
    build_failed(&error.to_string())
}

/// The version of the harness `harness` that the image's label names.
fn label_version(info: &ImageInfo, harness: &str) -> Result<semver::Version, ImageError> {
    let text = info
        .labels
        .get(HARNESS_VERSION_LABEL)
        .ok_or_else(|| unreadable(&format!("{harness}: the image has no version label")))?;
    semver::Version::from_str(text)
        .map_err(|_| unreadable(&format!("{harness}: the version label is not a version")))
}

/// Lower-case hex of `bytes`.
fn hex_of(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        hex.extend(char::from_digit(u32::from(byte >> 4), 16));
        hex.extend(char::from_digit(u32::from(byte & 0xf), 16));
    }
    hex
}

/// The digest of the files `files` under `dir`, in the order given: each path, a NUL, its bytes
/// and a NUL.
fn files_digest<P: AsRef<Path>>(dir: &Path, files: &[P]) -> Result<String, std::io::Error> {
    let mut hasher = sha2::Sha256::new();
    for relative in files {
        hasher.update(relative.as_ref().to_string_lossy().as_bytes());
        hasher.update([0_u8]);
        hasher.update(std::fs::read(dir.join(relative))?);
        hasher.update([0_u8]);
    }
    Ok(hex_of(&hasher.finalize()))
}

/// The first digits of the digest of the files of [`ENV_SOURCES`] under `dir`, in name order:
/// the files the env build stages, and no other.
fn env_digest(dir: &Path) -> Result<String, std::io::Error> {
    let mut names = ENV_SOURCES;
    names.sort_unstable();
    let mut hex = files_digest(dir, &names)?;
    hex.truncate(SOURCE_DIGITS);
    Ok(hex)
}

/// Runs `digest` over `dir` on a blocking thread; `what` names the sources in an error.
async fn off_thread(
    digest: fn(&Path) -> Result<String, std::io::Error>,
    dir: PathBuf,
    what: &'static str,
) -> Result<String, ImageError> {
    tokio::task::spawn_blocking(move || digest(&dir))
        .await
        .map_err(|error| build_failed(&format!("the digest task ended: {error}")))?
        .map_err(|error| build_failed(&format!("cannot read the {what} sources: {error}")))
}

/// The tag of the base image built from the context `dir` with `build_args`. The tag follows the
/// content and the arguments, so it names the image they make.
///
/// # Errors
/// [`std::io::Error`] when a file of the context cannot be read.
pub(crate) fn base_tag(
    dir: &Path,
    build_args: &[(String, String)],
) -> Result<String, std::io::Error> {
    Ok(base_tag_of(context_digest(dir)?.as_str(), build_args)) // BORROW: explicit .as_str()
}

/// The tag of the gateway's sidecar image built from the context `dir`:
/// `candler-gateway:src-<digits>`, the first digits of the context's digest, so the tag names the
/// image the sources make and an image built from other sources is never found under it.
///
/// # Errors
/// [`std::io::Error`] when a file of the context cannot be read.
pub(crate) fn sidecar_tag(dir: &Path) -> Result<String, std::io::Error> {
    let mut hex = context_digest(dir)?;
    hex.truncate(SOURCE_DIGITS);
    Ok(format!("{SIDECAR_REPO}:src-{hex}"))
}

/// The base tag of sources whose digest is `sources`, built with `build_args`:
/// `candler-base:src-<digits>`, the first digits of the sha256 of `sources` and a NUL, then each
/// argument's name, a NUL, its value and a NUL.
fn base_tag_of(sources: &str, build_args: &[(String, String)]) -> String {
    let mut hasher = sha2::Sha256::new();
    hasher.update(sources.as_bytes());
    hasher.update([0_u8]);
    for (name, value) in build_args {
        hasher.update(name.as_bytes());
        hasher.update([0_u8]);
        hasher.update(value.as_bytes());
        hasher.update([0_u8]);
    }
    let mut hex = hex_of(&hasher.finalize());
    hex.truncate(SOURCE_DIGITS);
    format!("{BASE_REPO}:src-{hex}")
}

/// The hex digest of the build context `dir`, whose Dockerfile is `dir/Dockerfile`: the digest of
/// its `BuildContext`.
///
/// # Errors
/// [`std::io::Error`] when a file of the context cannot be read.
pub fn context_digest(dir: &Path) -> Result<String, std::io::Error> {
    let context = BuildContext::read(&dir.join("Dockerfile"), dir)?;
    let digest = context.digest().map_err(std::io::Error::other)?;
    Ok(digest.hex().to_owned()) // BORROW: the caller owns the text
}

/// The digest of an extension over the env image it builds on, with the listing of its context:
/// the sha256 of the env id, a NUL and the digest of the [`BuildContext`] the listing and the
/// Dockerfile make. The listing is what is staged, so the tag names what the build sees.
fn extension_digest(
    env: &ImageId,
    extension: &Extension,
) -> Result<(String, Listing), std::io::Error> {
    let listing = BuildContext::walk().list(&extension.context)?;
    let context = BuildContext::of(&extension.dockerfile, &listing)?;
    let digest = context.digest().map_err(std::io::Error::other)?;
    let mut hasher = sha2::Sha256::new();
    hasher.update(env.0.as_bytes());
    hasher.update([0_u8]);
    hasher.update(digest.hex().as_bytes());
    Ok((hex_of(&hasher.finalize()), listing))
}

/// Whether the compiler can take `name` as a file of the source mount.
fn source_name_ok(name: &str) -> bool {
    !name.is_empty() && !name.starts_with(['-', '.']) && !name.contains(['/', '\\', '\0'])
}

/// The compile container: it removes itself, has a writable `/tmp` only, reaches the package
/// index over the default bridge network, and mounts the sources read-only.
#[must_use]
pub(crate) fn compile_spec(image: &ImageId, sources: &Path, names: &[String]) -> ControlSpec {
    let limits = HardLimits {
        pids_limit: 256,
        memory: String::from("2g"),
        cpus: None,
        tmpfs: vec![String::from("/tmp")],
        env_volume: false,
    };
    let mut command: Vec<String> = [COMPILE_SECONDS, "sh", "-c", COMPILE_SCRIPT, "sh"]
        .iter()
        // BORROW: `.to_owned()` makes each word an owned argument
        .map(|word| (*word).to_owned())
        .collect();
    command.extend(names.iter().map(|name| format!("{SOURCE_MOUNT}/{name}")));
    ControlSpec::new(&image.0, limits)
        .network(ControlNetwork::Bridge)
        .entrypoint("timeout")
        .env(vec![String::from("UV_NO_CACHE=1")])
        .mount(format!(
            "type=bind,src={},dst={SOURCE_MOUNT},readonly",
            sources.display()
        ))
        .command(command)
}

/// The compile, for the platform the image runs on.
const COMPILE_SCRIPT: &str = "exec uv pip compile --python-version 3.12 \
--python-platform \"$(uname -m)-unknown-linux-gnu\" --no-header \"$@\"";

fn unreadable(detail: &str) -> ImageError {
    ImageError::VersionUnreadable {
        // BORROW: .to_owned() keeps the description in the error
        detail: detail.to_owned(),
    }
}

/// The environment of a probe container: a home the read-only root leaves writable, and the state
/// variables the harness's driver declares, set by the function a run sets them with.
#[must_use]
pub(crate) fn probe_env(harness: &dyn HarnessDriver) -> Vec<(String, String)> {
    let mut env = vec![(String::from("HOME"), String::from(PROBE_HOME))];
    env.extend(layout::state_env(&harness.state_paths(), PROBE_HOME));
    env
}

/// The control container that prints the version: it has no network, no capabilities and a
/// read-only root with a tmpfs at `/tmp`, it carries `env`, and its entrypoint is a coreutils
/// `timeout` over the probe `command`.
#[must_use]
pub(crate) fn probe_spec(
    image: &ImageRef,
    env: &[(String, String)],
    command: &[String],
) -> ControlSpec {
    let mut tail: Vec<&str> = vec![PROBE_SECONDS];
    // BORROW: explicit .as_str() lends each word of the probe
    tail.extend(command.iter().map(String::as_str));
    timeout_spec(image, env, &tail)
}

/// A control container of `image` that runs `tail` under `timeout`, with `env` set and a tmpfs at
/// `/tmp`.
#[must_use]
pub(crate) fn timeout_spec(
    image: &ImageRef,
    env: &[(String, String)],
    tail: &[&str],
) -> ControlSpec {
    let limits = HardLimits {
        pids_limit: 64,
        memory: String::from("256m"),
        cpus: None,
        tmpfs: vec![String::from(PROBE_TMPFS)],
        env_volume: false,
    };
    ControlSpec::new(&image.id.0, limits)
        .entrypoint("timeout")
        .env(
            env.iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect(),
        )
        // BORROW: `.to_owned()` makes each word an owned argument
        .command(tail.iter().map(|word| (*word).to_owned()).collect())
}

/// The digest of the image lock the build starts from: the bare sha256 hex of the lock bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockDigest(pub String);

/// The `isolation.build.*` settings and the lock they build from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildSetting {
    /// The bytes of the resolved requirement lock the env layer installs.
    pub lock: Vec<u8>,
    /// The experiment's own layer on top of the env image, when it names one.
    pub extension: Option<Extension>,
    /// The names of the files deleted from the env after the install
    /// (`isolation.build.prune`).
    pub prune: Vec<String>,
}

/// An experiment's own Dockerfile (`isolation.build.{dockerfile, context}`), built `FROM` the env
/// image pinned by its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extension {
    /// The Dockerfile.
    pub dockerfile: PathBuf,
    /// The build context directory.
    pub context: PathBuf,
}

/// One requirement source the env lock is compiled from: a requirements file or a project file
/// the compiler reads under its own name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockSource {
    /// The file name the compiler sees.
    pub name: String,
    /// The file's bytes.
    pub bytes: Vec<u8>,
}

/// What [`ImageService::lock`] compiles: the experiment's requirement sources and nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockRequest {
    /// The sources, in the order the experiment lists them.
    pub sources: Vec<LockSource>,
}

/// Why an image could not be provided.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ImageError {
    /// The service is not implemented.
    #[error("image service is not available: {detail}")]
    Unavailable {
        /// Which call.
        detail: String,
    },
    /// The build failed.
    #[error("image build failed: {detail}")]
    Build {
        /// What the build reported.
        detail: String,
    },
    /// The lock bytes do not have the digest the caller named.
    #[error("the lock does not match its digest")]
    LockMismatch,
    /// The binary in the image and its label name different versions of the harness.
    #[error("the image label says {label} but the {harness} binary says {binary}")]
    VersionMismatch {
        /// The id of the harness.
        harness: String,
        /// The version the label names.
        label: String,
        /// The version the binary prints.
        binary: String,
    },
    /// The version output named no version.
    #[error("the harness version cannot be read: {detail}")]
    VersionUnreadable {
        /// What is wrong with the output.
        detail: String,
    },
}

/// Provides the image of a job.
pub trait ImageService: Send + Sync {
    /// Compiles the requirement lock of the env layer from `request`, for the base image's
    /// interpreter and platform. A request without sources has the empty lock.
    ///
    /// # Errors
    /// [`ImageError::Build`] when the compile fails.
    fn lock<'a>(&'a self, request: &'a LockRequest) -> BoxFuture<'a, Result<Vec<u8>, ImageError>>;

    /// Finds the image the lock names, building it when docker does not have it.
    ///
    /// # Errors
    /// [`ImageError::LockMismatch`] when the lock bytes are not the lock the digest names,
    /// [`ImageError::Build`] when a build fails, [`ImageError::VersionMismatch`] when the built
    /// image's label and binary disagree.
    fn ensure<'a>(
        &'a self,
        lock: &'a LockDigest,
        setting: &'a BuildSetting,
    ) -> BoxFuture<'a, Result<ImageRef, ImageError>>;

    /// Reads the version of the harness inside the image: the driver's version probe runs in a
    /// control container, and the driver parses what it prints.
    ///
    /// # Errors
    /// [`ImageError::VersionUnreadable`] when the output names no version.
    fn harness_version<'a>(
        &'a self,
        image: &'a ImageRef,
    ) -> BoxFuture<'a, Result<semver::Version, ImageError>>;
}

#[cfg(test)]
mod tests;
