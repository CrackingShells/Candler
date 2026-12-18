//! The container half of isolation: mounts, the run command, expiry, the stop hook, the guard and
//! the label sweeper, and the [`DockerIsolation`] that ties them together.

pub mod exec;
pub mod expiry;
pub mod guard;
pub mod mounts;
pub mod run;
pub mod stop;
pub mod sweeper;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use candler_harness::spec::{Cell, CommandSpec, Workspace};
use candler_schemas::container::{ContainerLabels, ContainerRecord, ContainerRole};
use candler_schemas::primitives::{ContainerId, Digest, JobId, Marker, RunKey};
use futures::future::BoxFuture;

use self::guard::{ContainerGuard, GuardError};
use self::mounts::{MountMode, MountRoots, MountSpec, mounts};
use self::run::{agent_argv, build_start_request};
use self::stop::ContainerStopHook;
use self::sweeper::ContainerSweeper;
use super::driver::DockerDriver;
use super::gateway::ChildRecorder;
use super::layout::{
    CONTAINER_HOME, CONTAINER_WORKDIR, EXPIRY_MARGIN, LABEL_EXPERIMENT, LABEL_JOB, LABEL_ROLE,
    LABEL_RUN,
};
use super::model::{
    ContainerOutcome, ContainerPlan, ContainerRef, ContainerSweep, GatewayHandle, ImageId,
    ImageRef, Inspect, LabelSel, Limits, Refusal, SweepScope, UserSpec,
};
use super::{
    EndFacts, ExecOutput, IsolatedRequest, Isolation, IsolationError, RunOutputs, StartProbe,
};
use crate::supervise::hook::{HookError, StopHook};
use crate::supervise::stop::Exit;
use candler_schemas::execution::paths;

/// How long a collect command may run in its throwaway container.
const COLLECT_WALL: Duration = Duration::from_secs(120);

/// How long each docker call of a start probe may take.
const PROBE_CALL: Duration = Duration::from_secs(60);

/// The most bytes of a probed command's output a refusal keeps, taken from the end.
const PROBE_OUTPUT_LIMIT: usize = 4096;

/// The process limit of a container whose cell sets none.
const DEFAULT_PIDS: u32 = 512;

/// The memory limit of a container whose cell sets none.
const DEFAULT_MEMORY: &str = "4g";

/// The cpu limit of a container whose cell sets none.
const DEFAULT_CPUS: f64 = 2.0;

/// The name of the search path the plan sets.
pub const ENV_PATH: &str = "PATH";
/// The name of the home directory variable the plan sets.
pub const ENV_HOME: &str = "HOME";
/// The name of the virtual environment variable the plan sets.
pub const ENV_VIRTUAL_ENV: &str = "VIRTUAL_ENV";
/// The name of the locale variable the plan sets.
pub const ENV_LANG: &str = "LANG";
/// The names of the variables the plan sets itself, which an experiment's `env` table may not
/// name.
pub const PLAN_ENV_NAMES: [&str; 4] = [ENV_PATH, ENV_HOME, ENV_VIRTUAL_ENV, ENV_LANG];

/// The `PATH` of the agent: the environment layer first.
const AGENT_PATH: &str = "/opt/env/bin:/usr/local/bin:/usr/bin:/bin";

/// The virtual environment the image carries.
const AGENT_VENV: &str = "/opt/env";

/// The locale of the agent.
const AGENT_LANG: &str = "C.UTF-8";

/// The host directories a plan is made against, which no cell holds because a cell holds no
/// absolute path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DockerDirs {
    /// The job's `children/` directory, where the docker client's record is written.
    pub children: PathBuf,
    /// The project root a mount source may sit under.
    pub project_root: PathBuf,
    /// The store root a mount source may sit under.
    pub store_root: PathBuf,
}

/// Isolation through docker containers. It is built once per job, after the gateway starts, and
/// holds no plan and no hook: both belong to one run. A consumer that hosts a job holds it as the
/// [`Isolation`] it hands the runs ([`JobHost::isolation`](crate::jobs::orchestrate::session::JobHost)).
pub struct DockerIsolation {
    gateway: GatewayHandle,
    // TRAIT_OBJECT: the driver is docker, or a recording fake in tests
    docker: Arc<dyn DockerDriver>,
    guard: Arc<ContainerGuard>,
    // TRAIT_OBJECT: the sweeper is the label sweeper, or a fake in tests
    sweeper: Option<Arc<dyn ContainerSweeper>>,
    // TRAIT_OBJECT: the recorder is the job directory, or a fake in tests
    recorder: Option<Arc<dyn ChildRecorder>>,
    /// The agent container of each run that has one, by the run's key.
    created: Mutex<BTreeMap<String, ContainerId>>,
    dirs: Option<DockerDirs>,
    /// The address of each egress proxy on its allow network, for the agents' `--add-host`.
    proxies: std::collections::HashMap<super::model::NetworkName, String>,
}

/// The end facts of a request, read from its own hook.
struct HookFacts {
    // The hook is the request's own; the facts are what it kept.
    hook: Arc<ContainerStopHook>,
}

impl EndFacts for HookFacts {
    fn final_inspect(&self) -> Option<ContainerOutcome> {
        self.hook.final_inspect()
    }

    fn stop_agent<'a>(&'a self, run: &'a RunKey) -> BoxFuture<'a, Result<(), HookError>> {
        Box::pin(self.hook.stop_agent(run))
    }
}

/// The host directory a run's agent container mounts as its home, under the run directory
/// `run_dir`. The harness's state directories are made here too, so the mounted directory and
/// the state paths are one place.
#[must_use]
pub(crate) fn agent_home(run_dir: &Path) -> PathBuf {
    run_dir.join("home")
}

impl DockerIsolation {
    /// An isolation that reaches the provider through `gateway`.
    #[must_use]
    pub(crate) fn new(
        gateway: GatewayHandle,
        docker: Arc<dyn DockerDriver>,
        guard: Arc<ContainerGuard>,
    ) -> Self {
        // TRAIT_OBJECT: the driver is docker, or a recording fake in tests
        Self {
            gateway,
            docker,
            guard,
            sweeper: None,
            recorder: None,
            created: Mutex::new(BTreeMap::new()),
            dirs: None,
            proxies: std::collections::HashMap::new(),
        }
    }

    /// The same isolation whose stop hooks sweep through `sweeper`.
    #[must_use]
    pub(crate) fn with_sweeper(mut self, sweeper: Arc<dyn ContainerSweeper>) -> Self {
        // TRAIT_OBJECT: the sweeper is chosen by the job runtime and by tests
        self.sweeper = Some(sweeper);
        self
    }

    /// The same isolation whose agent containers are recorded through `recorder`.
    #[must_use]
    pub(crate) fn with_recorder(mut self, recorder: Arc<dyn ChildRecorder>) -> Self {
        // TRAIT_OBJECT: the recorder is chosen by the job runtime and by tests
        self.recorder = Some(recorder);
        self
    }

    /// The same isolation whose allowlisted agents reach their hosts through `proxies`.
    #[must_use]
    pub fn with_egress_proxies(mut self, proxies: &[super::gateway::EgressProxy]) -> Self {
        for proxy in proxies {
            // BORROW: the isolation owns the network name and the address
            self.proxies.insert(proxy.network.clone(), proxy.ip.clone());
        }
        self
    }

    /// The same isolation planning against `dirs`.
    #[must_use]
    pub(crate) fn with_dirs(mut self, dirs: DockerDirs) -> Self {
        self.dirs = Some(dirs);
        self
    }

    /// The gateway the agent's containers reach the provider through.
    #[must_use]
    pub const fn gateway<'a>(&'a self) -> &'a GatewayHandle {
        &self.gateway
    }

    /// The read driver the isolation inspects through.
    #[must_use]
    pub fn docker(&self) -> Arc<dyn DockerDriver> {
        Arc::clone(&self.docker)
    }

    /// The guard that destroys the run's containers.
    #[must_use]
    pub(crate) fn guard(&self) -> Arc<ContainerGuard> {
        Arc::clone(&self.guard)
    }
}

fn plan_error(detail: &str) -> IsolationError {
    IsolationError::Plan {
        // BORROW: .to_owned() keeps the description in the error
        detail: detail.to_owned(),
    }
}

/// The user the container runs as: the host user on a Linux engine, the image's own elsewhere.
#[cfg(target_os = "linux")]
fn container_user() -> UserSpec {
    UserSpec::Host {
        uid: rustix::process::getuid().as_raw(),
        gid: rustix::process::getgid().as_raw(),
    }
}

/// The user the container runs as: the host user on a Linux engine, the image's own elsewhere.
#[cfg(not(target_os = "linux"))]
const fn container_user() -> UserSpec {
    UserSpec::Engine
}

/// The limits the cell sets, over the defaults.
fn cell_limits(cell: &Cell<'_>) -> Result<Limits, IsolationError> {
    let pids = match cell
        .value_str(paths::ISOLATION_LIMITS_PIDS)
        .map_err(|error| crate::isolation::cell_path_error(&error))?
    {
        None => DEFAULT_PIDS,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| plan_error("isolation.limits.pids is not a process count"))?,
    };
    let memory = match cell
        .value_str(paths::ISOLATION_LIMITS_MEMORY)
        .map_err(|error| crate::isolation::cell_path_error(&error))?
    {
        None => String::from(DEFAULT_MEMORY),
        // BORROW: .to_owned() copies the limit out of the cell
        Some(value) => value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| plan_error("isolation.limits.memory is not a string"))?,
    };
    let cpus = match cell
        .value_str(paths::ISOLATION_LIMITS_CPUS)
        .map_err(|error| crate::isolation::cell_path_error(&error))?
    {
        None => DEFAULT_CPUS,
        Some(value) => value
            .as_f64()
            .filter(|n| n.is_finite() && *n > 0.0)
            .ok_or_else(|| plan_error("isolation.limits.cpus is not a positive number"))?,
    };
    Ok(Limits {
        pids_limit: pids,
        memory,
        cpus,
    })
}

impl Isolation for DockerIsolation {
    fn plan(
        &self,
        cell: &Cell<'_>,
        workspace: &Workspace<'_>,
    ) -> Result<ContainerPlan, IsolationError> {
        let dirs = self
            .dirs
            .as_ref()
            .ok_or_else(|| plan_error("the isolation has no directories to plan against"))?;
        let image = cell
            .value_str(paths::ISOLATION_IMAGE)
            .map_err(|error| crate::isolation::cell_path_error(&error))?
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| plan_error("isolation.image is missing"))?;
        let allowlist = match cell
            .value_str(paths::ISOLATION_EGRESS)
            .map_err(|error| crate::isolation::cell_path_error(&error))?
        {
            None => None,
            Some(value) => crate::resolve::steps::egress::settle(Some(value), None)
                .map_err(|error| plan_error(error.detail()))?,
        };
        let job_id = self
            .gateway
            .container
            .labels
            .get(LABEL_JOB)
            .and_then(|text| text.parse::<candler_schemas::primitives::JobId>().ok())
            .ok_or_else(|| plan_error("the gateway container carries no job label"))?;
        let (network, egress) = self
            .gateway
            .agent_networks(
                &job_id,
                allowlist.as_deref(),
                cell.value_str(paths::ISOLATION_NETWORK)
                    .map_err(|error| crate::isolation::cell_path_error(&error))?
                    .and_then(serde_json::Value::as_str),
            )
            .map_err(|detail| plan_error(&detail))?;
        let add_hosts = match (&allowlist, &egress) {
            (Some(list), Some(allow))
                if network.as_str() == self.gateway.network.as_str()
                    && *allow != self.gateway.egress =>
            {
                let ip = self.proxies.get(allow).ok_or_else(|| {
                    plan_error("the job started no egress proxy for the cell's allowlist")
                })?;
                let mut hosts: Vec<&str> = list.iter().map(|entry| entry.host.as_str()).collect();
                hosts.sort_unstable();
                hosts.dedup();
                hosts
                    .into_iter()
                    .map(|host| (host.to_owned(), ip.clone())) // BORROW: the plan owns its entries
                    .collect()
            }
            _ => Vec::new(),
        };
        let wall = cell
            .value_str(paths::BUDGET_PER_RUN_WALL_S)
            .map_err(|error| crate::isolation::cell_path_error(&error))?
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| plan_error("budget.per_run.wall_s is missing"))?;
        let job = self
            .gateway
            .container
            .labels
            .get(LABEL_JOB)
            .ok_or_else(|| plan_error("the gateway container carries no job label"))?;
        let mut labels = super::model::Labels::new()
            .with(LABEL_JOB, job)
            .with(LABEL_ROLE, "agent");
        if let Some(experiment) = self.gateway.container.labels.get(LABEL_EXPERIMENT) {
            labels = labels.with(LABEL_EXPERIMENT, experiment);
        }
        let root = workspace.root();
        let run_dir = root
            .parent()
            .ok_or_else(|| plan_error("the workspace has no run directory"))?;
        let home = agent_home(run_dir);
        std::fs::create_dir_all(&home).map_err(|source| IsolationError::Plan {
            detail: format!("the home directory cannot be made: {source}"),
        })?;
        let mut plan = ContainerPlan {
            image: ImageRef {
                // BORROW: the owned copy is made where it is needed
                id: ImageId(image.to_owned()),
                harness_version: None,
            },
            labels,
            mounts: vec![
                MountSpec {
                    // BORROW: .to_path_buf() copies the root into the mount
                    source: root.to_path_buf(),
                    target: String::from(CONTAINER_WORKDIR),
                    mode: MountMode::ReadWrite,
                },
                MountSpec {
                    source: home,
                    target: String::from(CONTAINER_HOME),
                    mode: MountMode::ReadWrite,
                },
            ],
            env: vec![
                (String::from(ENV_PATH), String::from(AGENT_PATH)),
                (String::from(ENV_HOME), String::from(CONTAINER_HOME)),
                (String::from(ENV_VIRTUAL_ENV), String::from(AGENT_VENV)),
                (String::from(ENV_LANG), String::from(AGENT_LANG)),
            ],
            gateway: None,
            state: Vec::new(),
            network,
            egress,
            add_hosts,
            limits: cell_limits(cell)?,
            record_dir: dirs.children.clone(), // BORROW: the plan owns its directory
            user: container_user(),
            workdir: String::from(CONTAINER_WORKDIR),
            home: String::from(CONTAINER_HOME),
            expiry: Duration::from_secs(wall),
            // BORROW: the roots are copied out of the directories
            project_root: dirs.project_root.clone(),
            // BORROW: the roots are copied out of the directories
            store_root: dirs.store_root.clone(),
            interactive: cell
                .value_str(paths::RUNNER_MODE)
                .map_err(|error| crate::isolation::cell_path_error(&error))?
                .and_then(serde_json::Value::as_str)
                == Some(crate::resolve::steps::session::MODE_SESSION),
        };
        let env_root: candler_schemas::primitives::FieldPath =
            paths::ENV
                .parse()
                .map_err(|error: candler_schemas::primitives::FormatError| {
                    plan_error(&error.to_string())
                })?;
        if let Some(table) = cell
            .table_at(&env_root)
            .map_err(|error| plan_error(&error.to_string()))?
        {
            for (name, value) in table {
                let text = value
                    .as_str()
                    .ok_or_else(|| plan_error(&format!("env.{name} is not a string")))?;
                plan.env.push((name, text.to_owned())); // BORROW: the plan owns its values
            }
        }
        plan.mounts = mounts(&plan, &MountRoots::from_plan(&plan)).map_err(|source| {
            IsolationError::Plan {
                detail: source.to_string(),
            }
        })?;
        Ok(plan)
    }

    fn run_request<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        command: CommandSpec,
        marker: Marker,
        key: RunKey,
        outputs: RunOutputs,
    ) -> BoxFuture<'a, Result<IsolatedRequest, IsolationError>> {
        Box::pin(async move {
            let base_url = self.gateway.run_base_url(&key);
            let sweeper = self.sweeper.as_ref().map(Arc::clone).ok_or_else(|| {
                IsolationError::Unavailable {
                    detail: String::from("DockerIsolation::with_sweeper"),
                }
            })?;
            let job: JobId = plan
                .labels
                .get(LABEL_JOB)
                .and_then(|text| text.parse().ok())
                .ok_or_else(|| IsolationError::Plan {
                    detail: format!("the plan carries no valid `{LABEL_JOB}` label"),
                })?;
            let argv = agent_argv(plan, &command, &key, &base_url, &self.gateway.dummy_token)
                .map_err(|source| IsolationError::Plan {
                    detail: source.to_string(),
                })?;
            // The first two words are `docker create`; the driver supplies them.
            let cid = self
                .docker
                .create(argv.into_iter().skip(2).collect())
                .await
                .map_err(|source| IsolationError::Docker {
                    detail: source.to_string(),
                })?;
            let ready = async {
                self.record_agent(plan, &key, &cid).await?;
                self.created
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(key.to_string(), cid.clone()); // BORROW: the map keeps its own id
                let mut stop_hook = ContainerStopHook::new(self.guard(), sweeper, job);
                if let Some(view) = outputs.observer.as_ref() {
                    stop_hook = stop_hook.with_observer(Arc::clone(view)); // BORROW: the hook shares the run's live view
                }
                let hook = Arc::new(stop_hook);
                // TRAIT_OBJECT: the request carries its hook as the supervisor's trait
                let attached: Arc<dyn StopHook> = Arc::<ContainerStopHook>::clone(&hook);
                let request = build_start_request(
                    self.docker.as_ref(),
                    plan,
                    &cid,
                    marker,
                    &key,
                    Some(attached),
                    outputs,
                )
                .map_err(|source| IsolationError::Plan {
                    detail: source.to_string(),
                })?;
                // TRAIT_OBJECT: the caller reads the facts without the docker type
                let end_facts: Arc<dyn EndFacts> = Arc::new(HookFacts { hook });
                Ok::<_, IsolationError>(
                    IsolatedRequest::new(request, end_facts).with_container(cid.clone()), // BORROW: the failure arm destroys the id
                )
            }
            .await;
            match ready {
                Ok(request) => Ok(request),
                Err(error) => {
                    // The container was created and never ran: destroy it by the id create returned,
                    // and report the original error whatever the destroy did.
                    self.created
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .remove(&key.to_string());
                    let _ = self.destroy_cid(plan, &key, &cid).await; // EXPLICIT: a refusal or failure of the destroy stays in the guard's record and the job-close sweep
                    Err(error)
                }
            }
        })
    }

    fn collect_and_destroy<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        workspace: &'a Workspace<'a>,
        exit: &'a Exit,
        key: &'a RunKey,
    ) -> BoxFuture<'a, Result<ContainerOutcome, IsolationError>> {
        let _ = (workspace, exit);
        Box::pin(async move {
            let cid = self
                .created
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(&key.to_string())
                .cloned();
            let Some(cid) = cid else {
                // No container was created for this run: nothing is known to destroy.
                return Ok(ContainerOutcome {
                    inspect: None,
                    sweep: ContainerSweep {
                        unknown: true,
                        ..ContainerSweep::default()
                    },
                });
            };
            Ok(self.destroy_cid(plan, key, &cid).await)
        })
    }

    fn collect_exec<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        command: &'a CommandSpec,
    ) -> BoxFuture<'a, Result<ExecOutput, IsolationError>> {
        Box::pin(async move {
            let args = exec::collect_spec(plan, command, COLLECT_WALL)
                .map(|spec| spec.args())
                .map_err(|source| IsolationError::Plan {
                    detail: source.to_string(),
                })?;
            self.docker
                .capture_exec(args, COLLECT_WALL + EXPIRY_MARGIN)
                .await
                .map_err(|source| IsolationError::Docker {
                    detail: source.to_string(),
                })
        })
    }

    fn start_probe<'a>(
        &'a self,
        plan: &'a ContainerPlan,
        command: &'a CommandSpec,
        key: RunKey,
        wait: Duration,
    ) -> BoxFuture<'a, Result<StartProbe, IsolationError>> {
        Box::pin(async move {
            let docker_error =
                |source: crate::isolation::docker::DockerError| IsolationError::Docker {
                    detail: source.to_string(),
                };
            // The output of the command is read from the engine's log, which keeps standard
            // output only for this client: the command's error stream is folded into it.
            let mut argv = vec![
                String::from("sh"),
                String::from("-c"),
                String::from("exec \"$@\" 2>&1"),
                String::from("sh"),
            ];
            argv.extend(command.argv().iter().cloned()); // BORROW: the wrapped command owns its words
            let mut builder = CommandSpec::builder().argv(argv);
            for entry in command.env_overlay() {
                builder = builder.env(entry.clone()); // BORROW: the wrapped command owns its entries
            }
            let wrapped = builder.build().map_err(|source| IsolationError::Plan {
                detail: source.to_string(),
            })?;
            let mut held_open = plan.clone(); // BORROW: the probe's plan keeps its own `-i`
            held_open.interactive = true;
            let base_url = self.gateway.run_base_url(&key);
            let create = agent_argv(
                &held_open,
                &wrapped,
                &key,
                &base_url,
                &self.gateway.dummy_token,
            )
            .map_err(|source| IsolationError::Plan {
                detail: source.to_string(),
            })?;
            let cid = self
                .docker
                .create(create.into_iter().skip(2).collect())
                .await
                .map_err(docker_error)?;
            let id = cid.as_str().to_owned(); // BORROW: the docker calls take the id as text
            let seen = async {
                self.docker
                    .capture(vec![String::from("start"), id.clone()], PROBE_CALL) // BORROW: the call owns its id
                    .await?;
                tokio::time::sleep(wait).await;
                let state = self
                    .docker
                    .capture(
                        vec![
                            String::from("inspect"),
                            String::from("--format"),
                            String::from("{{.State.Running}}"),
                            id.clone(), // BORROW: the call owns its id
                        ],
                        PROBE_CALL,
                    )
                    .await?;
                if String::from_utf8_lossy(&state).trim() == "true" {
                    return Ok(StartProbe::Running);
                }
                let logs = self
                    .docker
                    .capture(vec![String::from("logs"), id.clone()], PROBE_CALL) // BORROW: the call owns its id
                    .await?;
                let tail = logs.len().saturating_sub(PROBE_OUTPUT_LIMIT);
                let text = String::from_utf8_lossy(logs.get(tail..).unwrap_or_default());
                Ok(StartProbe::Exited {
                    output: text.into_owned(),
                })
            }
            .await;
            // The container is removed by its id whichever way the reads ended.
            let _ = self.destroy_cid(plan, &key, &cid).await; // EXPLICIT: a refusal of the destroy stays in the guard's record and the job-close sweep
            seen.map_err(docker_error)
        })
    }
}

impl DockerIsolation {
    /// Destroys the container `cid` the run `key` created, through the guard in the run's scope:
    /// one verification, then `stop` and `rm`. A refusal or a failure is in the outcome, never an
    /// error.
    async fn destroy_cid(
        &self,
        plan: &ContainerPlan,
        key: &RunKey,
        cid: &ContainerId,
    ) -> ContainerOutcome {
        let reader = self.guard.reader();
        // BORROW: .as_str() hands the id to docker
        let inspect = reader.inspect(cid.as_str()).await.ok();
        let target = match &inspect {
            Some(taken) => Some(ContainerRef::new(
                taken.id.clone(),      // BORROW: the reference owns the id
                taken.labels.clone(),  // BORROW: the reference owns the labels
                taken.created.clone(), // BORROW: the reference owns the time
            )),
            None => self.listed_agent(plan, cid).await,
        };
        let mut sweep = ContainerSweep::default();
        let Some(target) = target else {
            sweep.unknown = true;
            return ContainerOutcome { inspect, sweep };
        };
        let scope = SweepScope::Run(key.clone()); // BORROW: the scope owns its key
        match self.guard.destroy(&target, &scope).await {
            Ok(destroyed) if !destroyed.absent => sweep.destroyed.push(target),
            Ok(_) => {}
            Err(GuardError::Refused(why)) => sweep.refused.push(Refusal {
                container: target.cid,
                reason: why.code().to_owned(), // BORROW: owned reason code
            }),
            Err(GuardError::Docker { .. } | GuardError::View { .. }) => sweep.unknown = true,
        }
        ContainerOutcome { inspect, sweep }
    }

    /// Writes the `container-record/1` of the agent container `cid`, from its own inspect.
    async fn record_agent(
        &self,
        plan: &ContainerPlan,
        key: &RunKey,
        cid: &ContainerId,
    ) -> Result<(), IsolationError> {
        let recorder = self
            .recorder
            .as_ref()
            .ok_or_else(|| IsolationError::Unavailable {
                detail: String::from("no recorder is attached to the isolation"),
            })?;
        let inspect = self
            .guard
            .reader()
            .inspect(cid.as_str()) // BORROW: .as_str() hands the id to docker
            .await
            .map_err(|source| IsolationError::Docker {
                detail: source.to_string(),
            })?;
        let record = Self::agent_record(plan, key, &inspect)?;
        recorder
            .record_child(&record)
            .map_err(|error| IsolationError::Unavailable {
                detail: format!("the container record cannot be written: {error}"),
            })
    }
    /// The `container-record/1` of the agent container `inspect` describes, for the run `key` of
    /// the plan's job.
    fn agent_record(
        plan: &ContainerPlan,
        key: &RunKey,
        inspect: &Inspect,
    ) -> Result<ContainerRecord, IsolationError> {
        let label = |name: &str| {
            inspect
                .labels
                .get(name)
                .ok_or_else(|| plan_error("the agent container lacks a candler label"))
        };
        let job: JobId = label(LABEL_JOB)?
            .parse()
            .map_err(|_| plan_error("the agent container's job label is not a job id"))?;
        let planned: Option<JobId> = plan
            .labels
            .get(LABEL_JOB)
            .and_then(|text| text.parse().ok());
        if planned.as_ref() != Some(&job) {
            return Err(plan_error("the agent container belongs to another job"));
        }
        let run = Marker::for_run(key);
        // BORROW: .as_str() compares the label with the run's marker
        if label(LABEL_RUN)? != run.as_str() {
            return Err(plan_error("the agent container belongs to another run"));
        }
        let experiment: Digest = label(LABEL_EXPERIMENT)?
            .parse()
            .map_err(|_| plan_error("the agent container's experiment label is not a digest"))?;
        let image_id: Digest = inspect
            .image
            .0
            // BORROW: .as_str() reads the image id as a digest
            .as_str()
            .parse()
            .map_err(|_| plan_error("the agent container's image id is not a digest"))?;
        let spawned_at = crate::supervise::now().map_err(|error| IsolationError::Unavailable {
            detail: format!("the clock cannot be read: {error}"),
        })?;
        ContainerRecord::builder()
            // BORROW: .clone() gives the record its own id and time
            .cid(inspect.id.clone())
            .labels(ContainerLabels::new(job, run, experiment))
            .created_at(inspect.created.clone())
            .image_id(image_id)
            .role(ContainerRole::Agent)
            .spawned_at(spawned_at)
            .build()
            .map_err(|error| plan_error(&error.to_string()))
    }

    /// The agent container `cid` of the plan's job as docker lists it by label, when an inspect
    /// of it failed: the guard needs its labels and creation time to act.
    async fn listed_agent(&self, plan: &ContainerPlan, cid: &ContainerId) -> Option<ContainerRef> {
        let selector = LabelSel {
            key: LABEL_JOB.to_owned(),                     // BORROW: owned label key
            value: plan.labels.get(LABEL_JOB)?.to_owned(), // BORROW: owned label value
        };
        let listed = self.guard.reader().ps_by_label(&selector).await.ok()?;
        listed.into_iter().find(|found| found.cid == *cid)
    }
}
