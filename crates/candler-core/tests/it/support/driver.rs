//! The one wrapper around a real harness driver that the guards use: it keeps everything the
//! driver decides (readers, census, classification, collection) and overrides only what a guard
//! cannot run for real, namely the layout and image of a fake container, the grace after a stop,
//! the session hooks, and a plan that names a fixed command.

use std::time::Duration;

use candler_harness::driver::{DriverError, HarnessDriver, Plan, Target};
use candler_harness::layout::HarnessLayout;
use candler_harness::reader::TraceReader;
use candler_harness::spec::{
    AgentSetting, Answer, BaseImage, Cell, CheckVerdict, CollectSpec, CommandSpec, DriverFact,
    GatewayEnv, HarnessId, LoadedFile, Observed, ProcessExit, SessionTracker, StatePath, StopSpec,
    Workspace,
};
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_schemas::primitives::FieldPath;
use candler_schemas::raw::StreamName;
use candler_schemas::trace::{EndedBy, Session};

use super::job_orchestrate::QuietDriver;

/// A harness driver whose stop waits `grace` when it is given one, whose plan is `fixed_plan`
/// when it is given one, and whose plan holds the session hooks only when `hooks` says so.
pub struct Graced<D> {
    /// The driver every other answer comes from.
    pub inner: D,
    /// The grace after the stop signal; `None` keeps the inner driver's own.
    pub grace: Option<Duration>,
    /// A plan to give in place of the inner driver's, for a guard that runs a fixed command.
    pub fixed_plan: Option<fn() -> Plan>,
    /// Whether the session hooks and the observers' settings file stay in the plan.
    pub hooks: bool,
}

impl Graced<ClaudeCodeDriver> {
    /// The Claude Code driver with a grace of one second past a closed input, and with its session
    /// hooks dropped unless `hooks`.
    pub fn session(hooks: bool) -> Self {
        Self {
            inner: ClaudeCodeDriver::new(),
            grace: Some(Duration::from_secs(1)),
            fixed_plan: None,
            hooks,
        }
    }
}

impl Graced<OpenCodeDriver> {
    /// The `OpenCode` driver that plans `plan` and stops with its own grace.
    pub fn planning(plan: fn() -> Plan) -> Self {
        Self {
            inner: OpenCodeDriver::new(),
            grace: None,
            fixed_plan: Some(plan),
            hooks: true,
        }
    }
}

impl<D> Graced<D> {
    /// This driver, stopping with `grace` after the stop signal in place of its inner driver's.
    #[must_use]
    pub const fn with_grace(mut self, grace: Duration) -> Self {
        self.grace = Some(grace);
        self
    }
}

impl<D: HarnessDriver> HarnessDriver for Graced<D> {
    fn config_check(&self, plan: &Plan) -> Option<CommandSpec> {
        self.inner.config_check(plan)
    }

    fn read_config_check(&self, output: &[u8]) -> CheckVerdict {
        self.inner.read_config_check(output)
    }

    fn workspace_instruction_file(&self) -> &'static str {
        self.inner.workspace_instruction_file()
    }

    fn layout(&self, path: &FieldPath) -> Option<Target> {
        HarnessLayout::new("fake", ".claude/skills", "AGENTS.md", "AGENTS.md").target(path)
    }

    fn base_image(&self) -> BaseImage {
        BaseImage::new("base", Vec::new())
    }

    fn detect(&self, _sample: &[u8]) -> Option<semver::Version> {
        None
    }

    fn id(&self) -> HarnessId {
        self.inner.id()
    }

    fn supported(&self) -> semver::VersionReq {
        self.inner.supported()
    }

    fn version_probe(&self) -> CommandSpec {
        self.inner.version_probe()
    }

    fn parse_version(&self, output: &[u8]) -> Result<semver::Version, DriverError> {
        self.inner.parse_version(output)
    }

    fn answer(&self, setting: AgentSetting) -> Answer {
        self.inner.answer(setting)
    }

    fn fact(&self, fact: DriverFact) -> Answer {
        self.inner.fact(fact)
    }

    fn plan(&self, cell: &Cell<'_>, workspace: &Workspace<'_>) -> Result<Plan, DriverError> {
        let mut plan = match self.fixed_plan {
            Some(fixed) => fixed(),
            None => self.inner.plan(cell, workspace)?,
        };
        if !self.hooks {
            if let Some(found) = plan.session.as_mut() {
                found.hooks = None;
            }
            // The observers' settings file is part of the hooks.
            plan.prepared
                .files
                .retain(|file| file.path.as_str() != ".candler/settings.json");
        }
        Ok(plan)
    }

    fn gateway(&self) -> Option<GatewayEnv> {
        self.inner.gateway()
    }

    fn state_paths(&self) -> Vec<StatePath> {
        self.inner.state_paths()
    }

    fn census_from_gateway(&self) -> bool {
        self.inner.census_from_gateway()
    }

    fn session_tracker(&self) -> Option<Box<dyn SessionTracker>> {
        self.inner.session_tracker()
    }

    fn stop(&self) -> StopSpec {
        let real = self.inner.stop();
        StopSpec::new(real.pre_stop, real.signal, self.grace.unwrap_or(real.grace))
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn live_reader(&self) -> Option<Box<dyn TraceReader>> {
        self.inner.live_reader()
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn offline_reader(
        &self,
        stream: &StreamName,
        servers: &[String],
    ) -> Option<Box<dyn TraceReader>> {
        self.inner.offline_reader(stream, servers)
    }

    fn classify_exit(&self, exit: &ProcessExit, sessions: &[Session]) -> EndedBy {
        self.inner.classify_exit(exit, sessions)
    }

    fn classify_end(
        &self,
        exit: &ProcessExit,
        sessions: &[Session],
        observed: &Observed,
    ) -> EndedBy {
        self.inner.classify_end(exit, sessions, observed)
    }

    fn collect(&self, workspace: &Workspace<'_>, observed: &Observed) -> Vec<CollectSpec> {
        self.inner.collect(workspace, observed)
    }

    fn loaded_instructions(&self, stream: &StreamName, bytes: &[u8]) -> Vec<LoadedFile> {
        self.inner.loaded_instructions(stream, bytes)
    }
}


/// The quiet harness with a live reader that reads Claude Code's stream-json, and an end of its
/// own: the exit classifies as completed and the observed end as an agent error, so the end a run
/// records says which of the two the core asked.
pub struct ObservingDriver(pub QuietDriver);

impl HarnessDriver for ObservingDriver {
    fn config_check(
        &self,
        plan: &candler_harness::driver::Plan,
    ) -> Option<candler_harness::spec::CommandSpec> {
        self.0.config_check(plan)
    }

    fn read_config_check(&self, output: &[u8]) -> candler_harness::spec::CheckVerdict {
        self.0.read_config_check(output)
    }

    fn workspace_instruction_file(&self) -> &'static str {
        self.0.workspace_instruction_file()
    }
    fn layout(
        &self,
        path: &candler_schemas::primitives::FieldPath,
    ) -> Option<candler_harness::driver::Target> {
        self.0.layout(path)
    }

    fn base_image(&self) -> candler_harness::spec::BaseImage {
        candler_harness::spec::BaseImage::new("base", Vec::new())
    }

    fn detect(&self, _sample: &[u8]) -> Option<semver::Version> {
        None
    }

    fn id(&self) -> HarnessId {
        self.0.id()
    }

    fn supported(&self) -> semver::VersionReq {
        self.0.supported()
    }

    fn version_probe(&self) -> CommandSpec {
        self.0.version_probe()
    }

    fn parse_version(&self, output: &[u8]) -> Result<semver::Version, DriverError> {
        self.0.parse_version(output)
    }

    fn answer(&self, setting: AgentSetting) -> Answer {
        self.0.answer(setting)
    }

    fn fact(&self, fact: DriverFact) -> Answer {
        self.0.fact(fact)
    }

    fn gateway(&self) -> Option<GatewayEnv> {
        self.0.gateway()
    }

    fn plan(&self, cell: &Cell<'_>, workspace: &Workspace<'_>) -> Result<Plan, DriverError> {
        self.0.plan(cell, workspace)
    }

    fn stop(&self) -> StopSpec {
        self.0.stop()
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn live_reader(&self) -> Option<Box<dyn TraceReader>> {
        Some(Box::new(
            candler_harness_claude_code::ClaudeCodeReader::new(),
        ))
    }

    // TRAIT_OBJECT: the host hands out its trace reader as a trait object
    fn offline_reader(
        &self,
        _stream: &StreamName,
        _servers: &[String],
    ) -> Option<Box<dyn TraceReader>> {
        None
    }

    fn classify_exit(&self, exit: &ProcessExit, sessions: &[Session]) -> EndedBy {
        self.0.classify_exit(exit, sessions)
    }

    fn classify_end(
        &self,
        _exit: &ProcessExit,
        _sessions: &[Session],
        _observed: &Observed,
    ) -> EndedBy {
        EndedBy::agent_error(None)
    }

    fn collect(&self, workspace: &Workspace<'_>, observed: &Observed) -> Vec<CollectSpec> {
        self.0.collect(workspace, observed)
    }
}
