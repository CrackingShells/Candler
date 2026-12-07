#![cfg(test)]
//! Guards for the refusal of ground truth in what the agent receives: an experiment whose
//! evaluator-only input has the bytes of a file in the experiment's Dockerfile or build context,
//! or in a referenced skill tree is refused at resolve with `isolation.ground_truth_exposed`.
//!
//! Every experiment is resolved as `candler run` resolves it, over a tree the test writes. The
//! expectations are digests worked by hand with `shasum -a 256` and the messages the author reads.

use crate::support;

use std::fs;
use std::path::PathBuf;
use std::str::FromStr as _;
use std::sync::Arc;

use candler_core::resolve::config::{Config, ConfigEnv};
use candler_core::resolve::layers::{FileValues, ResolveInput};
use candler_core::resolve::preflight::{ResolveError, Resolver};
use candler_core::resolve::reference::PinStore;
use candler_core::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep, TruthFile};
use candler_core::resolve::steps::reference_pin::ReferencePinStep;
use candler_core::supervise::{EventSink, Supervisor};
use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::{Digest, FieldPath, RunKey};
use candler_schemas::refusal::Refusal;
use candler_schemas::values::JsonValue;
use serde_json::{Value, json};

/// `printf 'CANARY-TRUTH\n' | shasum -a 256`.
const CANARY_SHA: &str = "e75708c483136fd4fcf30d513fd66ec9083bfc8c7000f5de6b97091da5469af2";
/// `printf 'skill\n' | shasum -a 256`: the bytes of the pinned test skill's `SKILL.md`.
const SKILL_SHA: &str = "3088e5b60779a95389e4ed08d2ecee6eaac2311c590dab3f2e4beb3090a54f00";
const CANARY: &str = "CANARY-TRUTH\n";

fn fp(text: &str) -> FieldPath {
    text.parse().expect("a field path")
}

fn js(value: Value) -> JsonValue {
    JsonValue::new(value).expect("a JSON value")
}

struct Silent;

impl EventSink for Silent {
    fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
}

/// The tree the experiment is resolved over.
struct Tree {
    tmp: tempfile::TempDir,
}

impl Tree {
    /// A tree with the experiment `exp/` (a Dockerfile and a context). Nothing holds the canary
    /// yet.
    fn new() -> Self {
        let tmp = tempfile::tempdir().expect("a temp dir");
        let root = tmp.path().canonicalize().expect("a real path");
        fs::create_dir_all(root.join("exp/ctx")).expect("directories");
        fs::write(root.join("exp/Dockerfile"), "ARG BASE\nFROM ${BASE}\n").expect("file");
        fs::write(root.join("exp/ctx/data"), "e\n").expect("file");
        Self { tmp }
    }

    fn root(&self) -> PathBuf {
        self.tmp.path().canonicalize().expect("a real path")
    }

    /// Writes the canary at `relative` below the tree, under another name than the truth's.
    fn plant(&self, relative: &str) {
        fs::write(self.root().join(relative), CANARY).expect("the canary");
    }
}

fn truth(sha: &str) -> GroundTruth {
    GroundTruth::new(vec![TruthFile {
        kind: "truth".to_owned(),
        path: "gt.txt".to_owned(),
        digest: Digest::from_str(&format!("sha256:{sha}")).expect("a digest"),
    }])
}

/// Resolves the tree's experiment as `candler run` does. `own_layer` gives the experiment's own
/// Dockerfile and context.
async fn resolve(tree: &Tree, truth: GroundTruth, own_layer: bool) -> Result<(), ResolveError> {
    let exp = tree.root().join("exp");
    let config = Arc::new(Config::load(&exp, &ConfigEnv::default()).expect("a config"));
    let (repo, commit) = support::job_orchestrate::skill_repo();
    let mut values: Vec<(FieldPath, JsonValue)> = Vec::new();
    if own_layer {
        values.push((fp("isolation.build.dockerfile"), js(json!("Dockerfile"))));
        values.push((fp("isolation.build.context"), js(json!("ctx"))));
    }
    values.push((fp("request.harness"), js(json!({"name": "claude-code"}))));
    values.push((
        fp("skills.htn"),
        js(json!({"source": repo, "commit": commit})),
    ));
    let layer = FileValues::new(values)
        .relative_to(&exp)
        .expect("absolute paths");
    let sink: Arc<dyn EventSink> = Arc::new(Silent);
    let pins = Arc::new(PinStore::new(Arc::new(Supervisor::new(sink))));
    let step = GroundTruthStep::new(truth, Arc::clone(&pins)).expect("a step");
    Resolver::new(config)
        .register(Box::new(ReferencePinStep::new(pins).expect("a step")))
        .expect("registers")
        .register(Box::new(step))
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(layer))
        .await
        .map(|_| ())
}

/// Guards: R01 §Contracts I8 — an evaluator-only input whose bytes sit in the experiment's build
/// context or in the referenced skill tree is refused with `isolation.ground_truth_exposed`, and
/// the message names the input and the place, even when the copy has another file name.
/// Oracle: the canary's and the skill's sha-256, worked by hand with `shasum -a 256`.
/// Bite: skip the experiment's build context, and the `experiment context` row passes.
#[tokio::test]
async fn refuses_ground_truth_in_every_agent_bound_place() {
    // (label, file to write the canary to, own layer, the truth's sha, the place)
    let rows = [
        (
            "experiment context",
            Some("exp/ctx/renamed.bin"),
            true,
            CANARY_SHA,
            "`renamed.bin` in the experiment's build context",
        ),
        (
            "experiment Dockerfile",
            Some("exp/Dockerfile"),
            true,
            CANARY_SHA,
            "the Dockerfile of the experiment's build context",
        ),
        (
            "referenced skill tree",
            None,
            false,
            SKILL_SHA,
            "`.claude/skills/htn/SKILL.md` in the reference at `skills.htn`",
        ),
    ];
    for (label, planted, own_layer, sha, place) in rows {
        let tree = Tree::new();
        if let Some(relative) = planted {
            tree.plant(relative);
        }
        let error = resolve(&tree, truth(sha), own_layer)
            .await
            .expect_err(label);
        assert_eq!(
            error.code().as_str(),
            "isolation.ground_truth_exposed",
            "{label}: {error}"
        );
        let text = error.to_string();
        assert!(
            text.contains("evaluator-only input `truth` (gt.txt)") && text.contains(place),
            "{label}: {text}"
        );
    }
}

/// Guards: R01 §Contracts I8 — an experiment whose agent-bound bytes hold no copy of its
/// evaluator-only input resolves, and an experiment with no evaluator-only input reads nothing:
/// its build context does not even exist.
/// Oracle: hand-written; the canary is written nowhere, and the second tree points at a context
/// directory that is absent, which any walk of it would fail on.
#[tokio::test]
async fn passes_without_a_copy_and_reads_nothing_without_ground_truth() {
    let tree = Tree::new();
    resolve(&tree, truth(CANARY_SHA), true)
        .await
        .expect("no copy, no refusal");
    fs::remove_dir_all(tree.root().join("exp/ctx")).expect("removes the context");
    resolve(&tree, GroundTruth::default(), true)
        .await
        .expect("nothing is read when there is no ground truth");
}

/// Guards: R01 §Contracts I8 / D9 — an empty evaluator-only file next to an empty file in the
/// build context is no copy, so the experiment resolves: every empty file has one digest.
/// Oracle: the sha-256 of no bytes, `printf '' | shasum -a 256`.
/// Bite: remove the empty-digest filter in `GroundTruth::named`, and the experiment is refused.
#[tokio::test]
async fn passes_when_only_empty_files_match() {
    const EMPTY_SHA: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let tree = Tree::new();
    fs::write(tree.root().join("exp/ctx/__init__.py"), "").expect("an empty file");
    resolve(&tree, truth(EMPTY_SHA), true)
        .await
        .expect("an empty file is no copy");
}
