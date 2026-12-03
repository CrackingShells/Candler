//! The ground-truth step: an evaluator-only input never sits in what the agent receives.
//!
//! The step holds the digest of every file of every evaluator-only input ([`GroundTruth`]). When
//! the set is empty it does nothing, and reads no file. Otherwise it digests the files that go
//! to the agent and refuses on the first byte-identical copy:
//! - the Dockerfile and the context of the image layer, whether the experiment or a plug-in
//!   environment wrote them;
//! - the agent inputs of the selected plug-in environment;
//! - the files of every reference the cell holds, as the pin step extracted them.
//!
//! A file with no byte never matches. Digests catch identical bytes only. A renamed file is found; a compressed, re-encoded or
//! otherwise transformed copy is not.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;

use candler_harness::skills::SkillTree;
use candler_schemas::execution::{ExperimentInput, ReferencePin, paths, takes_reference};
use candler_schemas::primitives::{Digest, FieldPath, FormatError, NameToken};
use futures::future::BoxFuture;

use super::image::context_dir;
use super::plugin_environment::{Fragment, STEP_BASE};
use crate::experiment::inputs::InputFiles;
use crate::resolve::legacy;
use crate::resolve::preflight::{
    CheckResult, PreflightError, PreflightStep, ResolveContext, StepReport,
};
use crate::resolve::reference::{PinStore, Pinned, skip_git};
use crate::tree::{BuildContext, Links, Names, Walk};
use candler_schemas::values::{JsonValue, ValueSource};

/// The name of the step.
pub const STEP_NAME: &str = "ground_truth@1";

/// The check that names an evaluator-only input found in what the agent receives.
pub const CHECK_EXPOSED: &str = "ground_truth_exposed@1";

/// Why an evaluator-only input is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GroundTruthRefusal {
    /// The bytes of an evaluator-only input are in what the agent receives.
    #[error("{detail}")]
    Exposed {
        /// The input, the place and what to do, for the author of the experiment.
        detail: String,
    },
}

impl GroundTruthRefusal {
    /// The check that names this refusal, as `name@token`.
    #[must_use]
    pub const fn check(&self) -> &'static str {
        match self {
            Self::Exposed { .. } => CHECK_EXPOSED,
        }
    }

    /// The refusal a failed check of the step stands for, when `check` names one.
    #[must_use]
    pub fn from_check(check: &str, detail: &str) -> Option<Self> {
        match check {
            CHECK_EXPOSED => Some(Self::Exposed {
                detail: detail.to_owned(), // BORROW: the refusal owns the detail
            }),
            // EXHAUSTIVE: any other check belongs to another step, which this refusal does not stand for
            _ => None,
        }
    }
}

/// One file of an evaluator-only input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TruthFile {
    /// The kind of the input the file belongs to.
    pub kind: String,
    /// The path of the file relative to the input's root.
    pub path: String,
    /// The digest of the file's bytes.
    pub digest: Digest,
}

/// The files of the evaluator-only inputs of one experiment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundTruth {
    files: Vec<TruthFile>,
    agent: Vec<TruthFile>,
}

impl GroundTruth {
    /// The ground truth that holds `files`.
    #[must_use]
    pub const fn new(files: Vec<TruthFile>) -> Self {
        Self {
            files,
            agent: Vec::new(),
        }
    }

    /// The ground truth that holds the evaluator-only files of `inputs`, checked against the
    /// files of the agent inputs whose kind is in `own_kinds`: the experiment's own, since a
    /// plug-in environment's agent inputs are walked by the step.
    #[must_use]
    pub fn from_inputs(inputs: &[InputFiles], own_kinds: &[String]) -> Self {
        let files_of = |wanted: &dyn Fn(&InputFiles) -> bool| -> Vec<TruthFile> {
            inputs
                .iter()
                .filter(|input| wanted(input))
                .flat_map(|input| {
                    input.entries.iter().map(|entry| TruthFile {
                        kind: input.kind.clone(), // BORROW: the file owns its kind
                        path: entry.path.to_string(),
                        digest: entry.sha256.clone(), // BORROW: the file owns its digest
                    })
                })
                .collect()
        };
        Self {
            files: files_of(&|input| input.evaluator),
            agent: files_of(&|input| !input.evaluator && own_kinds.contains(&input.kind)),
        }
    }

    /// Whether there is no evaluator-only file.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The evaluator-only files whose bytes are in the extraction `pinned`, each described as
    /// found in `place`. The one scan of a reference's extraction: the step and the planner's
    /// pre-pass both read it.
    ///
    /// # Errors
    /// [`PreflightError::Failed`] when the extraction cannot be read.
    pub(crate) async fn exposures_in(
        &self,
        place: &str,
        pinned: &Pinned,
    ) -> Result<Vec<String>, PreflightError> {
        let root = pinned.root().to_path_buf(); // BORROW: the blocking walk owns its path
        let files = tokio::task::spawn_blocking(move || walk_files(&root, true))
            .await
            .map_err(|e| failed(format!("a reference was not read: {e}")))?
            .map_err(|e| failed(format!("a reference cannot be read: {e}")))?;
        let base = pinned.pin().path.as_ref().map(ToString::to_string);
        let mut found = Vec::new();
        for (path, digest) in &files {
            if let Some(file) = self.named(digest) {
                // A file reference is shown by its own path; a tree by the path of the file in it.
                let shown = match &base {
                    Some(base) if !pinned.root().is_file() => format!("{base}/{path}"),
                    Some(base) => base.clone(), // BORROW: owned text
                    None => path.clone(),       // BORROW: owned text
                };
                found.push(describe(file, &format!("`{shown}` in {place}")));
            }
        }
        Ok(found)
    }

    /// The error that refuses the exposures `found`, when there are any.
    pub(crate) fn refusal_of(found: &[String]) -> Option<GroundTruthRefusal> {
        (!found.is_empty()).then(|| GroundTruthRefusal::Exposed {
            detail: format!(
                "{}: the agent would read the ground truth; remove the copy from what the agent receives",
                found.join("; ")
            ),
        })
    }

    /// The evaluator-only file whose bytes have `digest`.
    ///
    /// A file with no byte never matches: every empty file has one digest, and an empty
    /// `__init__.py` is no copy of an empty evaluator-only file.
    fn named(&self, digest: &Digest) -> Option<&TruthFile> {
        if *digest == Digest::of_bytes(&[]) {
            return None;
        }
        self.files.iter().find(|file| file.digest == *digest)
    }
}

/// Refuses a cell whose agent-bound bytes hold the bytes of an evaluator-only input.
pub struct GroundTruthStep {
    name: NameToken,
    truth: Arc<GroundTruth>,
    pins: Arc<PinStore>,
    skills: SkillTree,
}

impl GroundTruthStep {
    /// The step over `truth`, reading the extractions of `pins`, the plan's store; `skills` is
    /// where the harness reads the treatment's skills.
    ///
    /// # Errors
    /// [`FormatError`] when the step name is not a name token.
    pub fn new(
        truth: GroundTruth,
        pins: Arc<PinStore>,
        skills: SkillTree,
    ) -> Result<Self, FormatError> {
        Ok(Self {
            name: NameToken::from_str(STEP_NAME)?,
            truth: Arc::new(truth),
            pins,
            skills,
        })
    }
}

fn failed(detail: String) -> PreflightError {
    PreflightError::Failed { detail }
}

fn text_at(ctx: &ResolveContext, text: &str) -> Result<Option<String>, PreflightError> {
    let path = FieldPath::from_str(text).map_err(|e| failed(e.to_string()))?;
    Ok(ctx
        .get(&path)
        .and_then(|value| value.as_value().as_str())
        .map(str::to_owned)) // BORROW: the step owns the text
}

/// Whether the plug-in environment derived the value at `text`.
fn from_plugin(ctx: &ResolveContext, text: &str) -> bool {
    FieldPath::from_str(text).is_ok_and(|path| {
        ctx.sources.iter().any(|entry| {
            *entry.path() == path
                && matches!(
                    entry.source(),
                    ValueSource::Derived { step, .. } if step.name() == STEP_BASE
                )
        })
    })
}

/// The digest of every file below `path`, keyed by its path relative to `path`; a file gives its
/// own name. A symbolic link is skipped.
fn walk_files(path: &Path, screen: bool) -> Result<BTreeMap<String, Digest>, io::Error> {
    let mut out = BTreeMap::new();
    if fs::metadata(path)?.is_dir() {
        let walk = Walk::new(Links::Skip, Names::Lossy);
        let walk = if screen { walk.screen(skip_git) } else { walk };
        for entry in walk.list(path)?.entries() {
            out.insert(
                entry.rel.clone(), // BORROW: the map owns its keys
                Digest::of_reader(fs::File::open(&entry.abs)?)?,
            );
        }
    } else {
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        out.insert(name, Digest::of_reader(fs::File::open(path)?)?);
    }
    Ok(out)
}

/// What the agent gets from the image layer: where the files are, and who wrote them.
async fn context_exposures(
    ctx: &ResolveContext,
    truth: &GroundTruth,
    pins: &PinStore,
) -> Result<Vec<String>, PreflightError> {
    let dockerfile = text_at(ctx, paths::ISOLATION_BUILD_DOCKERFILE)?;
    let context = text_at(ctx, paths::ISOLATION_BUILD_CONTEXT)?;
    let (Some(dockerfile), Some(context)) = (dockerfile, context) else {
        return Ok(Vec::new());
    };
    let who = if from_plugin(ctx, paths::ISOLATION_BUILD_CONTEXT) {
        "the plug-in environment's build context"
    } else {
        "the experiment's build context"
    };
    // A `ref:` context is read from the extraction the pin step made.
    let context = context_dir(ctx, pins, &context).await?;
    let dockerfile = ctx.config.cwd.join(dockerfile);
    let inputs = tokio::task::spawn_blocking(move || BuildContext::read(&dockerfile, &context))
        .await
        .map_err(|e| failed(format!("the build inputs were not read: {e}")))?
        .map_err(|e| failed(format!("the build inputs cannot be read: {e}")))?;
    let mut found = Vec::new();
    if let Some(file) = truth.named(&inputs.dockerfile) {
        found.push(describe(file, &format!("the Dockerfile of {who}")));
    }
    for (path, digest) in &inputs.context {
        if let Some(file) = truth.named(digest) {
            found.push(describe(file, &format!("`{path}` in {who}")));
        }
    }
    Ok(found)
}

/// The agent inputs of the selected plug-in environment.
async fn input_exposures(
    ctx: &ResolveContext,
    truth: &GroundTruth,
) -> Result<Vec<String>, PreflightError> {
    // BORROW: explicit .as_slice()
    let Some(fragment) = Fragment::from_values(ctx.values.as_slice(), ctx.settings.as_slice())
        .ok() // EXPLICIT: an unreadable environment is refused by the plug-in environment step
        .flatten()
    else {
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    for input in &fragment.inputs {
        let root: PathBuf = fragment.dir.join(input.path());
        let files = tokio::task::spawn_blocking(move || walk_files(&root, false))
            .await
            .map_err(|e| failed(format!("an input was not read: {e}")))?
            .map_err(|e| failed(format!("the agent input cannot be read: {e}")))?;
        for (path, digest) in &files {
            if let Some(file) = truth.named(digest) {
                found.push(describe(
                    file,
                    &place_of_input(&fragment.selector, input, path),
                ));
            }
        }
    }
    Ok(found)
}

fn place_of_input(selector: &str, input: &ExperimentInput, path: &str) -> String {
    format!(
        "`{path}` in agent input `{}` of the plug-in environment `{selector}`",
        input.kind()
    )
}

fn describe(file: &TruthFile, place: &str) -> String {
    format!(
        "evaluator-only input `{}` ({}) has the bytes of {place}",
        file.kind, file.path
    )
}

/// The files of every reference the cell holds, read from the extraction of its pin. A treatment
/// of the retired form whose pin no step made is pinned here, through the same store.
async fn reference_exposures(
    ctx: &ResolveContext,
    truth: &GroundTruth,
    pins: &PinStore,
    skills: SkillTree,
) -> Result<Vec<String>, PreflightError> {
    let mut places = Vec::new();
    let mut found = Vec::new();
    for resolved in &ctx.values {
        let path = resolved.path();
        let Some(value) = resolved.value().map(JsonValue::as_value) else {
            continue;
        };
        if !takes_reference(path) || !value.is_object() {
            continue;
        }
        let held = serde_json::from_value::<ReferencePin>(value.clone()) // BORROW: `.clone()` hands the JSON to the deserializer
            .ok()
            .and_then(|pin| pins.held(&pin));
        match held {
            Some(pinned) => places.push((format!("the reference at `{path}`"), pinned)),
            // Closed: a table here that no pin step made was not scanned, so it is refused.
            None => found.push(format!(
                "the reference at `{path}` was not pinned, so its bytes were not scanned"
            )),
        }
    }
    if let Some(reference) = legacy::pinned_reference(ctx, skills) {
        let pinned = pins.pin(&reference).await.map_err(PreflightError::from)?;
        places.push(("the treatment's skill tree".to_owned(), pinned)); // BORROW: owned place
    }
    for (place, pinned) in places {
        found.extend(truth.exposures_in(&place, &pinned).await?);
    }
    Ok(found)
}

impl PreflightStep for GroundTruthStep {
    fn name<'a>(&'a self) -> &'a NameToken {
        &self.name
    }

    /// The agent must not receive the ground truth, so no later step builds an image.
    fn gate(&self) -> bool {
        true
    }

    fn run(
        &self,
        ctx: Arc<ResolveContext>,
    ) -> BoxFuture<'static, Result<StepReport, PreflightError>> {
        let step = self.name.clone(); // BORROW: the future owns the step name
        let truth = Arc::clone(&self.truth);
        let pins = Arc::clone(&self.pins);
        let skills = self.skills;
        Box::pin(async move {
            let report = StepReport::new(step);
            // No evaluator-only input: nothing is read.
            if truth.is_empty() {
                return Ok(report);
            }
            let mut found = context_exposures(&ctx, &truth, &pins).await?;
            found.extend(input_exposures(&ctx, &truth).await?);
            found.extend(truth.agent.iter().filter_map(|copy| {
                truth.named(&copy.digest).map(|file| {
                    describe(
                        file,
                        &format!("`{}` in agent input `{}`", copy.path, copy.kind),
                    )
                })
            }));
            found.extend(reference_exposures(&ctx, &truth, &pins, skills).await?);
            if found.is_empty() {
                return Ok(report);
            }
            let name = NameToken::from_str(CHECK_EXPOSED).map_err(|e| failed(e.to_string()))?;
            let detail = GroundTruth::refusal_of(&found)
                .map_or_else(String::new, |refusal| refusal.to_string());
            Ok(report.check(CheckResult::new(name, false, detail)))
        })
    }
}
