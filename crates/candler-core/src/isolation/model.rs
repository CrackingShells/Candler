//! The data the isolation modules share: images, containers, networks, labels, plans and
//! sweep results. These are plain values; the traits that act on them are in the sibling modules.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use candler_harness::spec::{GatewayEnv, StatePath};
use candler_schemas::container::SweepScope as WireScope;
use candler_schemas::primitives::{ContainerId, JobId, RunKey, Timestamp};
use url::Url;

use super::container::mounts::MountSpec;

/// The labels a container, an image or a network carries, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels(BTreeMap<String, String>);

impl Labels {
    /// No labels.
    #[must_use]
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Sets the label `key` to `value`, replacing an earlier value.
    #[must_use]
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.0.insert(key.to_owned(), value.to_owned());
        self
    }

    /// The value of the label `key`: how a consumer reads a label of a container, image or network.
    #[must_use]
    pub fn get<'a>(&'a self, key: &str) -> Option<&'a str> {
        self.0.get(key).map(String::as_str)
    }

    /// The labels in key order: how a consumer lists every label of a container, image or network.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }
}

/// The name of a docker network of a job: its internal network
/// `candler-<first 12 hex digits of the job id>-net`, or its egress network
/// `candler-<first 12 hex digits of the job id>-egress`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct NetworkName(String);

impl NetworkName {
    /// The network of `job`.
    #[must_use]
    pub(crate) fn for_job(job: &JobId) -> Self {
        Self(format!("candler-{}-net", Self::short(job)))
    }

    /// The egress network of `job`: user-defined and not internal. The gateway reaches its
    /// upstream on it, and the agent's container joins it only when its cell asks for
    /// `isolation.network = bridge`.
    #[must_use]
    pub(crate) fn egress_for_job(job: &JobId) -> Self {
        Self(format!("candler-{}-egress", Self::short(job)))
    }

    /// The allow network of `job` for the allowlist `list`:
    /// `candler-<first 12 hex digits of the job id>-allow-<first 8 hex digits of the list's
    /// digest>`. It is internal, holds one egress proxy and the agents whose cells carry that
    /// allowlist, and no other. The digest is the sha256 of the canonical entries, one per line.
    #[must_use]
    pub(crate) fn allow_for(job: &JobId, list: &[crate::resolve::steps::egress::HostPort]) -> Self {
        use sha2::{Digest as _, Sha256};
        use std::fmt::Write as _;

        let mut hasher = Sha256::new();
        for entry in list {
            hasher.update(entry.to_string().as_bytes());
            hasher.update(b"\n");
        }
        let mut short = String::new();
        for byte in hasher.finalize().iter().take(4) {
            // EXPLICIT: writing to a String cannot fail
            let _ = write!(short, "{byte:02x}");
        }
        Self(format!("candler-{}-allow-{short}", Self::short(job)))
    }

    /// Whether this is one of the networks of `job`: its internal, egress or an allow network.
    #[must_use]
    pub(crate) fn belongs_to(&self, job: &JobId) -> bool {
        let prefix = format!("candler-{}-", Self::short(job));
        self.0.strip_prefix(prefix.as_str()).is_some_and(|rest| {
            rest == "net"
                || rest == "egress"
                || rest.strip_prefix("allow-").is_some_and(|digest| {
                    digest.len() == 8
                        && digest
                            .bytes()
                            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                })
        })
    }

    /// The network `name` as a listing of docker shows it, when it is one of the networks of
    /// `job`; `None` for any other name.
    #[must_use]
    pub(crate) fn listed(job: &JobId, name: &str) -> Option<Self> {
        let found = Self(name.to_owned()); // BORROW: .to_owned() gives the name its own text
        found.belongs_to(job).then_some(found)
    }

    /// The first 12 hex digits of the job id.
    fn short(job: &JobId) -> String {
        job.as_str()
            .chars()
            .filter(char::is_ascii_hexdigit)
            .take(12)
            .collect()
    }

    /// The name as docker takes it: how a consumer names the network of a plan to docker.
    #[must_use]
    pub const fn as_str<'a>(&'a self) -> &'a str {
        // BORROW: explicit .as_str() instead of Deref coercion
        self.0.as_str()
    }
}

/// The id of an image as docker reports it, `sha256:<hex>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ImageId(pub String);

/// The digest of one layer of an image.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LayerDigest(pub String);

/// What docker says about an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImageInfo {
    /// The image id.
    pub id: ImageId,
    /// The layers, base first.
    pub layers: Vec<LayerDigest>,
    /// The labels the image carries.
    pub labels: Labels,
}

impl ImageInfo {
    /// What docker says about the image `id`.
    #[must_use]
    pub(crate) const fn new(id: ImageId, layers: Vec<LayerDigest>, labels: Labels) -> Self {
        Self { id, layers, labels }
    }
}

/// An image a run may start containers from, and the version of the harness inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImageRef {
    /// The image id.
    pub id: ImageId,
    /// The version the harness's version probe reports inside the image, when it has been read.
    pub harness_version: Option<semver::Version>,
}

/// A container as the guard and the sweeper see it: its id, labels and creation time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerRef {
    /// The container id.
    pub cid: ContainerId,
    /// The labels the container carries.
    pub labels: Labels,
    /// When docker created the container.
    pub created_at: Timestamp,
}

impl ContainerRef {
    /// A container with its labels and creation time.
    #[must_use]
    pub const fn new(cid: ContainerId, labels: Labels, created_at: Timestamp) -> Self {
        Self {
            cid,
            labels,
            created_at,
        }
    }
}

/// A container the guard declined to destroy, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The container.
    pub container: ContainerId,
    /// The rule that refused, as a reason code.
    pub reason: String,
}

/// What a destroy or a sweep did. `unknown` is set when it could not tell that it found every
/// container in scope.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContainerSweep {
    /// The containers destroyed, each as inspected right before the destroy; its labels carry
    /// the `candler.role` a `run.stray` entry reports.
    pub destroyed: Vec<ContainerRef>,
    /// The containers refused.
    pub refused: Vec<Refusal>,
    /// Whether the sweep could not tell that it was complete.
    pub unknown: bool,
}

/// How far a sweep reaches. The wire type of the same name has no payload; `SweepScope::wire`
/// maps onto it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum SweepScope {
    /// The containers of one run.
    Run(RunKey),
    /// The containers of the job that is running.
    CurrentJob,
    /// The containers of a job whose supervisor was lost.
    Lost(JobId),
}

impl SweepScope {
    /// The scope as the events name it.
    #[must_use]
    pub(crate) const fn wire(&self) -> WireScope {
        match self {
            Self::Run(_) => WireScope::Run,
            Self::CurrentJob => WireScope::CurrentJob,
            Self::Lost(_) => WireScope::Lost,
        }
    }
}

/// The state block of an inspected container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InspectState {
    /// The docker status word.
    pub status: String,
    /// Whether the container is running.
    pub running: bool,
    /// The exit code, once it has exited.
    pub exit_code: i64,
    /// Whether the kernel killed the container for memory.
    pub oom_killed: bool,
    /// When the container started.
    pub started_at: Option<Timestamp>,
    /// When the container finished.
    pub finished_at: Option<Timestamp>,
}

impl InspectState {
    /// A state block.
    #[must_use]
    pub const fn new(
        status: String,
        running: bool,
        exit_code: i64,
        oom_killed: bool,
        started_at: Option<Timestamp>,
        finished_at: Option<Timestamp>,
    ) -> Self {
        Self {
            status,
            running,
            exit_code,
            oom_killed,
            started_at,
            finished_at,
        }
    }
}

/// What `docker inspect` says about a container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inspect {
    /// The container id.
    pub id: ContainerId,
    /// The id of the image the container runs.
    pub image: ImageId,
    /// When docker created the container.
    pub created: Timestamp,
    /// The labels of the container.
    pub labels: Labels,
    /// The state block.
    pub state: InspectState,
}

impl Inspect {
    /// An inspect answer.
    #[must_use]
    pub const fn new(
        id: ContainerId,
        image: ImageId,
        created: Timestamp,
        labels: Labels,
        state: InspectState,
    ) -> Self {
        Self {
            id,
            image,
            created,
            labels,
            state,
        }
    }
}

/// What `docker network inspect` says about a network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NetworkInfo {
    /// The network name.
    pub name: NetworkName,
    /// Whether the network is internal.
    pub internal: bool,
    /// The labels of the network.
    pub labels: Labels,
}

/// A label selector for `docker ps` and `docker network ls`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LabelSel {
    /// The label key.
    pub key: String,
    /// The value it must have.
    pub value: String,
}

/// A request to build an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuildRequest {
    /// The build context directory.
    pub context: PathBuf,
    /// The tag the built image gets (`docker build -t`).
    pub tag: String,
    /// The build arguments, as `(name, value)` pairs (`--build-arg name=value`), in order.
    pub build_args: Vec<(String, String)>,
    /// The labels the image gets.
    pub labels: Labels,
}

/// The resource limits of a container.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Limits {
    /// The process limit.
    pub pids_limit: u32,
    /// The memory limit, in docker's own notation.
    pub memory: String,
    /// The cpu limit.
    pub cpus: f64,
}

/// Which user the container runs as.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum UserSpec {
    /// The image's own user.
    Engine,
    #[cfg_attr(not(test), expect(dead_code, reason = "only test builds construct it"))]
    /// The host user and group.
    Host {
        /// The user id.
        uid: u32,
        /// The group id.
        gid: u32,
    },
}

/// What a run's container is made of, decided before it starts.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ContainerPlan {
    /// The image to start from.
    pub image: ImageRef,
    /// The labels the container gets.
    pub labels: Labels,
    /// The mounts.
    pub mounts: Vec<MountSpec>,
    /// The environment, by name.
    pub env: Vec<(String, String)>,
    /// The names of the variables that carry the gateway's address and token to the agent, which
    /// the harness driver gives; `None` until the run takes them from its driver.
    pub gateway: Option<GatewayEnv>,
    /// The places the harness keeps state inside the home; each one is writable in the container.
    pub state: Vec<StatePath>,
    /// The network: the job's internal network, where the gateway answers.
    pub network: NetworkName,
    /// A second network the container joins: the job's egress network when the cell asks for
    /// `isolation.network = bridge`, or the allow network of its egress allowlist. Docker Engine 25 or newer takes both `--network` flags on
    /// one `docker run`, as long as both networks are user-defined.
    pub egress: Option<NetworkName>,
    /// `--add-host <name>:<ip>` entries, sorted by name: the listed hosts of an allowlisted agent,
    /// each pointing at its egress proxy. The address is a fact of this run, never a cell value.
    pub add_hosts: Vec<(String, String)>,
    /// The resource limits.
    pub limits: Limits,
    /// The job's `children/` directory, where the docker client's process record is written.
    pub record_dir: PathBuf,
    /// The user.
    pub user: UserSpec,
    /// The working directory inside the container.
    pub workdir: String,
    /// The home directory inside the container.
    pub home: String,
    /// The run's wall-clock cap, which the container's expiry is cut from.
    pub expiry: Duration,
    /// The project root; a mount source may sit under it.
    pub project_root: PathBuf,
    /// The store root; a mount source may sit under it.
    pub store_root: PathBuf,
    /// Whether the container keeps its standard input open (`docker run -i`): a session runs so,
    /// a headless run does not.
    pub interactive: bool,
}

/// What a run's container left behind: its final inspect, and what destroying it did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ContainerOutcome {
    /// The inspect taken before the container was destroyed, when it could be taken.
    pub inspect: Option<Inspect>,
    /// What the destroy did.
    pub sweep: ContainerSweep,
}

/// A running gateway: its container, where the agent reaches it and the token the agent sends.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct GatewayHandle {
    /// The gateway's container.
    pub container: ContainerRef,
    /// The base url the agent's container uses.
    pub base_url: Url,
    /// The network both containers share.
    pub network: NetworkName,
    /// The job's egress network, which the gateway reaches its upstream on. The agent's
    /// container joins it only when its cell asks for `isolation.network = bridge`.
    pub egress: NetworkName,
    /// The token the agent holds in place of the real one.
    pub dummy_token: String,
    /// The job's secret that run tags are made from. It never leaves this process.
    secret: [u8; 32],
}

impl std::fmt::Debug for GatewayHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GatewayHandle")
            .field("container", &self.container)
            .field("base_url", &self.base_url)
            .field("network", &self.network)
            .field("egress", &self.egress)
            .field("dummy_token", &self.dummy_token)
            .field("secret", &"<redacted>")
            .finish()
    }
}

impl GatewayHandle {
    /// A handle with a fresh 256-bit secret from the operating system.
    ///
    /// # Errors
    /// The error of reading the operating system's random bytes.
    pub fn new(
        container: ContainerRef,
        base_url: Url,
        network: NetworkName,
        egress: NetworkName,
        dummy_token: String,
    ) -> std::io::Result<Self> {
        use std::io::Read as _;

        let mut secret = [0_u8; 32];
        std::fs::File::open("/dev/urandom").and_then(|mut file| file.read_exact(&mut secret))?;
        Ok(Self {
            container,
            base_url,
            network,
            egress,
            dummy_token,
            secret,
        })
    }

    /// The networks an agent of a cell joins: the job's internal network, and a second one that
    /// depends on the cell. An allowlisted agent gets its own allow network and never the job's
    /// egress network; `isolation.network = bridge` gets the egress network; any other cell gets
    /// none.
    ///
    /// # Errors
    /// The text of the refusal when `network` is neither `internal` nor `bridge`.
    pub(crate) fn agent_networks(
        &self,
        job: &JobId,
        allowlist: Option<&[crate::resolve::steps::egress::HostPort]>,
        network: Option<&str>,
    ) -> Result<(NetworkName, Option<NetworkName>), String> {
        match network {
            None | Some("internal") => Ok((
                self.network.clone(), // BORROW: the plan owns its network
                allowlist.map(|list| NetworkName::allow_for(job, list)),
            )),
            Some("bridge") => Ok((
                self.network.clone(),      // BORROW: the plan owns its network
                Some(self.egress.clone()), // BORROW: the plan owns its network
            )),
            Some(_) => Err(String::from(
                "isolation.network is neither internal nor bridge",
            )),
        }
    }

    /// The tag of one run: the first 32 hex characters of sha256 over the job's secret, a zero
    /// byte and the run key. An agent that does not hold the secret cannot name another run's tag.
    #[must_use]
    pub(crate) fn run_tag(&self, run: &RunKey) -> String {
        use sha2::{Digest as _, Sha256};
        use std::fmt::Write as _;

        let mut hasher = Sha256::new();
        hasher.update(self.secret);
        hasher.update([0_u8]);
        hasher.update(run.to_string().as_bytes());
        let mut text = String::with_capacity(32);
        for byte in hasher.finalize().iter().take(16) {
            let _ = write!(text, "{byte:02x}");
        }
        text
    }

    /// The base url of one run: `<base_url>/r/<tag>/run/<run key>`. The gateway strips the prefix
    /// before the upstream and logs the tag and the run key, so a log line names its run.
    #[must_use]
    pub(crate) fn run_base_url(&self, run: &RunKey) -> Url {
        let text = format!(
            "{}/r/{}/run/{run}",
            // BORROW: explicit .as_str() instead of Deref coercion
            self.base_url.as_str().trim_end_matches('/'),
            self.run_tag(run)
        );
        Url::parse(&text).unwrap_or_else(|_| self.base_url.clone())
    }
}
