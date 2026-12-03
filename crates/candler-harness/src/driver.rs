//! The harness driver: what the runner needs from one agent harness, as data.
//!
//! A driver returns commands, stop and collect specs and readers, and never acts on a process:
//! the core runs every command and HTTP call a driver describes. No method is `async`, so drivers
//! are usable as `dyn` trait objects.

use candler_schemas::primitives::{FieldPath, RelPath};
use candler_schemas::raw::StreamName;
use candler_schemas::refusal::pointer_of;
use candler_schemas::trace::{EndedBy, Session};

use crate::reader::TraceReader;
use crate::skills::SkillTree;
use crate::spec::{
    AgentSetting, Answer, BaseImage, Cell, CheckVerdict, CollectSpec, CommandSpec,
    CommandSpecError, DriverFact, FileRoot, GatewayEnv, HarnessId, LoadedFile, Observed, Prepared,
    PreparedFile, ProcessExit, SessionSpec, SessionTracker, StatePath, StopSpec, Workspace,
};

/// Why a driver could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DriverError {
    /// A cell that lacks a value the driver needs.
    #[error("cell has no value for `{path}`")]
    MissingValue {
        /// The field the driver needs.
        path: FieldPath,
    },
    /// A cell value the driver cannot use.
    #[error("cell value for `{path}` cannot be used: {detail}")]
    InvalidValue {
        /// The field that holds the value.
        path: FieldPath,
        /// What is wrong with it.
        detail: String,
    },
    /// Two MCP servers whose names make a tool name read two ways: `<first>_` begins the name of
    /// `second`.
    #[error("servers `{first}` and `{second}` are ambiguous: a tool name that begins `{first}_{rest}` could belong to either", rest = second.strip_prefix(format!("{first}_").as_str()).unwrap_or_default())]
    AmbiguousServers {
        /// The shorter name.
        first: String,
        /// The longer name, which begins with the shorter one and `_`.
        second: String,
    },
    /// A setting the harness has no way to honour, refused rather than dropped.
    #[error("{harness} cannot honour {path}: {detail}")]
    Unsupported {
        /// The pointer into the experiment file of the setting.
        path: String,
        /// The harness's name, as its users write it.
        harness: String,
        /// Why the harness cannot honour it, and what it accepts instead.
        detail: String,
    },
    /// The output of the version probe, which names no version.
    #[error("version output cannot be read: {detail}")]
    VersionOutput {
        /// What is wrong with the output.
        detail: String,
    },
    /// A command the driver could not build.
    #[error(transparent)]
    Command(#[from] CommandSpecError),
    /// The harness's own check rejects a file Candler installed for the cell.
    #[error("Candler installed {installed} at {at}; {harness} rejects it: {output}")]
    HarnessRejectedInput {
        /// The pointer into the experiment file of the setting the file comes from.
        path: String,
        /// What Candler installed.
        installed: String,
        /// Where Candler installed it.
        at: String,
        /// The harness's name, as its users write it.
        harness: String,
        /// What the harness's check printed.
        output: String,
    },
    /// The workspace instruction text and a declared input mount a file at one path.
    #[error("`{path}` and the input `{input}` both mount a file at `{file}`")]
    InstructionsCollide {
        /// The pointer into the experiment file of the instruction text.
        path: String,
        /// The input that mounts the same path.
        input: String,
        /// The path both mount.
        file: String,
    },
    /// A record of a session that a tracker cannot read.
    #[error("session record cannot be read: {detail}")]
    Record {
        /// What is wrong with the record.
        detail: String,
    },
}

impl DriverError {
    /// The refusal of `setting`, which the harness `harness` cannot honour for the reason `detail`.
    ///
    /// The pointer is the setting's place in the experiment file: a `budget` field sits under
    /// `/budget`, and any other setting is a key of `[fixed]`, written as its dotted path.
    #[must_use]
    pub fn unsupported(setting: &FieldPath, harness: &str, detail: &str) -> Self {
        let text = setting.to_string(); // BORROW: .to_string() gives owned text
        let path = if setting.segments().next() == Some("budget") {
            pointer_of(setting.segments())
        } else {
            pointer_of(["fixed", text.as_str()])
        };
        Self::Unsupported {
            path,
            harness: harness.to_owned(), // BORROW: .to_owned() makes the owned text
            detail: detail.to_owned(),   // BORROW: .to_owned() makes the owned text
        }
    }
}

/// What a driver does for one cell in one workspace, built once so every part reads the same
/// settings.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Plan {
    /// The files and the environment the driver adds before the launch.
    pub prepared: Prepared,
    /// The headless command that runs the cell.
    pub command: CommandSpec,
    /// How the harness runs the cell as a session, or `None` for a harness that runs none.
    pub session: Option<SessionSpec>,
    /// The files the core mounts read-only at the workspace root, each by name: the instruction
    /// text of the workspace. Empty when the cell sets none.
    pub workspace_files: Vec<PreparedFile>,
}

impl Plan {
    /// A plan that prepares `prepared` and runs `command` headless, with no session.
    #[must_use]
    pub const fn new(prepared: Prepared, command: CommandSpec) -> Self {
        Self {
            prepared,
            command,
            session: None,
            workspace_files: Vec::new(),
        }
    }

    /// This plan with `session` as the session that runs the cell, in place of any it held.
    #[must_use]
    pub fn with_session(self, session: SessionSpec) -> Self {
        Self {
            session: Some(session),
            ..self
        }
    }
}

/// Where a harness lays out a reference: a tree it reads as a directory, or a file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// A directory that receives the extracted tree: a skill.
    Dir {
        /// The root the directory is under.
        root: FileRoot,
        /// The directory, relative to the root.
        dir: RelPath,
    },
    /// A file that receives the extracted file: an instruction file.
    File {
        /// The root the file is under.
        root: FileRoot,
        /// The file, relative to the root.
        path: RelPath,
    },
}

/// What the runner needs from one harness, returned as data for the core to act on.
pub trait HarnessDriver: Send + Sync {
    /// The harness's name and version token.
    fn id(&self) -> HarnessId;

    /// The harness versions this driver supports.
    fn supported(&self) -> semver::VersionReq;

    /// The command whose output names the installed harness version.
    fn version_probe(&self) -> CommandSpec;

    /// The harness version named by the output of the version probe.
    ///
    /// # Errors
    /// Returns [`DriverError::VersionOutput`] if `output` names no version.
    fn parse_version(&self, output: &[u8]) -> Result<semver::Version, DriverError>;

    /// The command that has the harness check the configuration files `plan` installs, run in the
    /// cell's image without network, or `None` for a harness with no check. The answer agrees
    /// with [`DriverFact::ConfigCheck`]: a driver that states the fact refused returns `None`,
    /// and one that states it mapped returns a command.
    ///
    /// The core runs the command and keeps what it printed on standard output and on standard
    /// error. The exit status does not decide the verdict, so a command that reports a finding by
    /// exiting non-zero, and one that reports on standard error, are read by
    /// [`HarnessDriver::read_config_check`]. The check could not run, and the job is refused for
    /// that, when the command cannot be started, exits `124` (the core's timeout), `125`, `126` or
    /// `127`, is ended by a signal, prints nothing, or prints more than the core keeps.
    fn config_check(&self, plan: &Plan) -> Option<CommandSpec>;

    /// What the output of [`HarnessDriver::config_check`] says of the files; a driver with no
    /// check reads every output as clean.
    ///
    /// `output` is the command's standard output followed by its standard error, as one byte
    /// string, whatever its exit status; it is never empty and never cut short. The driver reads
    /// a finding wherever the harness prints one.
    fn read_config_check(&self, output: &[u8]) -> CheckVerdict;

    /// The name of the file the harness reads at the root of the workspace as instructions.
    fn workspace_instruction_file(&self) -> &'static str;

    /// How the driver meets `setting`: what the harness does for it, what Candler does in its
    /// place, or why nobody does. Every key has an answer; there is no default.
    fn answer(&self, setting: AgentSetting) -> Answer;

    /// What the driver does on its own, as `fact` asks. Every key has an answer; there is no
    /// default.
    fn fact(&self, fact: DriverFact) -> Answer;

    /// What the driver does for `cell` in `workspace`: the files and the environment it adds
    /// before the launch, the headless command, and the session, if the harness runs one. The core
    /// asks once per run and reads every part from the one plan.
    ///
    /// # Errors
    /// Returns [`DriverError::MissingValue`] if the cell lacks a value the driver needs.
    /// Returns [`DriverError::InvalidValue`] if a value cannot be used.
    /// Returns [`DriverError::Unsupported`] for a setting the harness cannot honour.
    /// Returns [`DriverError::Command`] if a command cannot be built.
    fn plan(&self, cell: &Cell<'_>, workspace: &Workspace<'_>) -> Result<Plan, DriverError>;

    /// Refuses a cell that sets something the driver cannot honour, with the error
    /// [`HarnessDriver::plan`] gives for it, so the core can refuse the cell before any job
    /// starts. The default accepts every cell.
    ///
    /// # Errors
    /// [`DriverError`] for the first setting of the cell the driver cannot honour.
    fn check_settings(&self, cell: &Cell<'_>) -> Result<(), DriverError> {
        let _ = cell;
        Ok(())
    }

    /// The names of the variables through which the core hands the gateway to the agent, or
    /// `None` for a driver that names none. The core sets the values; a driver whose
    /// configuration needs the address or the token writes a reference to the variable's name
    /// into it (`prepare`), so no value passes through the driver. A driver the core runs against
    /// the gateway names its variables: there is no default set of names.
    fn gateway(&self) -> Option<GatewayEnv> {
        None
    }

    /// The places the harness keeps state inside the agent's home. The core creates each one per
    /// run and sets its variable, so a run never reads or leaves another run's state. A harness
    /// with no state of its own beyond the home keeps the default, an empty list.
    ///
    /// No two paths are the same path, and a [`crate::spec::StateKind::File`] is never another
    /// path's parent. A file inside a directory the driver also lists is fine: the core creates
    /// parents, and no state path is mounted on its own.
    fn state_paths(&self) -> Vec<StatePath> {
        Vec::new()
    }

    /// Whether the census is the tool names the gateway saw in the model requests (the harness
    /// has no init event), reported as the inventory and labelled
    /// [`crate::spec::CensusSource::Gateway`], or comes from the live reader's init report. A run
    /// none of whose requests carry tools leaves the census unrecorded, never an empty set.
    fn census_from_gateway(&self) -> bool {
        false
    }

    /// The instruction files the harness loaded, as `stream` shows them: `bytes` is that
    /// stream as the core archived it for the run. A driver reads the streams it knows and lists nothing for any other. An empty list means no file was
    /// observed, and the census records nothing.
    fn loaded_instructions(&self, stream: &StreamName, bytes: &[u8]) -> Vec<LoadedFile> {
        let _ = (stream, bytes);
        Vec::new()
    }

    /// Where a treatment's skill tree comes from and where the harness reads it.
    fn skills(&self) -> SkillTree;

    /// Where this harness lays out the reference the cell holds at `path`, or `None` when it lays
    /// nothing out there: hooks, MCP server trees and agent plug-ins take no reference, and
    /// `instructions.global.<another harness>` is another driver's. The runner calls this when it
    /// stages a cell (the planner, depth 4 of the treatment-record campaign), places the
    /// resolver's extraction at the answer, and `collect()` leaves it out of the run's output.
    ///
    /// The default lays out `skills.<name>` where [`HarnessDriver::skills`] writes it, so a driver
    /// that answers only `skills()` keeps working. `manifest_v2` removes `skills()` and
    /// [`SkillTree`] and with them this default.
    fn layout(&self, path: &FieldPath) -> Option<Target> {
        crate::layout::from_skills(self, path)
    }

    /// The build context of the harness's base image and the build arguments that pin its
    /// version.
    fn base_image(&self) -> BaseImage;

    /// The streams the harness collects after a run, each read offline by
    /// [`HarnessDriver::offline_reader`]. The default is none.
    fn offline_streams(&self) -> Vec<StreamName> {
        Vec::new()
    }

    /// The harness version the start of a raw stream names, or `None` when the stream is not the
    /// harness's. A version outside [`HarnessDriver::supported`] is still the harness's: the core
    /// alone decides whether it is supported.
    fn detect(&self, sample: &[u8]) -> Option<semver::Version>;

    /// A tracker that follows a session from its stream frames and hook records, or `None` for a
    /// harness that runs none.
    fn session_tracker(&self) -> Option<Box<dyn SessionTracker>> {
        // TRAIT_OBJECT: the core selects drivers and trackers at runtime
        None
    }

    /// How the core stops the harness.
    fn stop(&self) -> StopSpec;

    /// The reader of the harness's live output, or `None` if the harness streams none. The core
    /// feeds the child's stdout to it whenever there is one. A driver whose harness writes its
    /// events elsewhere may return a Lines reader that emits no events and only reports the
    /// session ids it sees; `live_events` then means only that events arrive before the exit.
    fn live_reader(&self) -> Option<Box<dyn TraceReader>>; // TRAIT_OBJECT: the core selects drivers and readers at runtime

    /// The reader of a stream the core collected after the run, such as an export, or `None` if
    /// the driver reads no such stream. `servers` are the names of the MCP servers the run's cell
    /// declared, which a harness that spells a call `<server>_<tool>` needs to tell a server's tool
    /// from another one; a stream read with no cell (an ingested trace) is given none.
    fn offline_reader(
        &self,
        stream: &StreamName,
        servers: &[String],
    ) -> Option<Box<dyn TraceReader>>; // TRAIT_OBJECT: the core selects drivers and readers at runtime

    /// How the run ended, read from the exit and the parsed sessions rather than from the exit
    /// status alone: an exit 0 with an error result is an agent error. A run the experimenter
    /// stopped (job budget, `candler kill`) is classified by the core, whatever this returns.
    fn classify_exit(&self, exit: &ProcessExit, sessions: &[Session]) -> EndedBy;

    /// How the run ended, from the exit, the parsed sessions and the live reader's last word.
    /// The core calls this one. The default is [`HarnessDriver::classify_exit`], which ignores
    /// `observed`. A harness whose exit status covers several endings overrides it: only the
    /// stream's last error event or the export tells them apart.
    fn classify_end(
        &self,
        exit: &ProcessExit,
        sessions: &[Session],
        observed: &Observed,
    ) -> EndedBy {
        let _ = observed;
        self.classify_exit(exit, sessions)
    }

    /// What the core collects after the run. `observed` is what the live reader reported, so the
    /// ids a collect command needs come from the live reader's `observed()`.
    fn collect(&self, workspace: &Workspace<'_>, observed: &Observed) -> Vec<CollectSpec>;
}
