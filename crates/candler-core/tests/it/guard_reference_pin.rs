#![cfg(test)]
//! Guards for `reference_pin@1`: a reference becomes its pin, and the source it was read from
//! stays out of what the cell hashes.

use std::path::Path;
use std::sync::Arc;

use candler_core::resolve::config::{Config, UserConfig};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::{ResolveError, Resolver};
use candler_core::resolve::reference::PinStore;
use candler_core::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep, TruthFile};
use candler_core::resolve::steps::reference_pin::{ReferencePinStep, ReferenceRefusal};
use candler_core::supervise::{EventSink, Supervisor};
use candler_harness::skills::SkillTree;
use candler_schemas::primitives::Digest;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::{Value, json};

use super::guard_treatment_source::{OtherRoots, Silent, comparable, fp, git, js, two_checkouts};

fn supervisor() -> Arc<Supervisor> {
    // TRAIT_OBJECT: the supervisor reports to no job
    let sink: Arc<dyn EventSink> = Arc::new(Silent);
    Arc::new(Supervisor::new(sink))
}

fn config(cwd: &Path) -> Arc<Config> {
    Arc::new(Config::new(
        cwd.to_owned(),
        None,
        UserConfig::default(),
        Some(cwd.join("state")),
    ))
}

/// Resolves the file values `values`, written in `cwd`, through the pin step alone, with `extra`
/// as explicit values (what `--set` gives).
async fn resolve(
    values: Vec<(&str, Value)>,
    explicit: Vec<(&str, Value)>,
    cwd: &Path,
) -> Result<Resolution, ResolveError> {
    let pins = Arc::new(PinStore::new(supervisor()));
    // The cell digest needs the typed root the retired treatment step derives.
    let treatment = ("treatment", json!({"name": "demo"}));
    let file = FileValues::new(
        values
            .into_iter()
            .chain([treatment])
            .map(|(p, v)| (fp(p), js(v)))
            .collect(),
    )
    .relative_to(cwd)
    .expect("paths");
    let mut input = ResolveInput::new(Vec::new()).file(file);
    for (path, value) in explicit {
        input = input.explicit(fp(path), js(value));
    }
    Resolver::new(config(cwd))
        .register(Box::new(ReferencePinStep::new(pins).expect("a step")))
        .expect("registers")
        .register(Box::new(OtherRoots {
            name: "roots@1".parse().expect("a name@token"),
        }))
        .expect("registers")
        .resolve(input)
        .await
}

fn value_at<'a>(resolution: &'a Resolution, path: &str) -> &'a Value {
    resolution
        .values
        .iter()
        .find(|v| v.path().as_str() == path)
        .and_then(ResolvedValue::value)
        .map_or_else(|| panic!("no value at {path}"), JsonValue::as_value)
}

fn skill(source: &Path) -> Value {
    json!({"source": source.to_str().expect("UTF-8"), "path": ".claude/skills/demo", "tag": "v1"})
}

/// Guards: gate 1 of `reference_resolver` — a reference at a path that takes one is replaced in
/// the cell by its pin: the tag's commit, the path, and the digest of the extraction; two
/// checkouts of one commit give one cell digest, and the sources differ only in `from`.
/// Oracle: `git rev-parse v1` in the checkout; the digest is the canonical JSON of the one file
/// `SKILL.md` (`# skill\n`) written by hand.
/// Bite: leave the reference's `source` in the pin.
#[tokio::test]
async fn a_reference_becomes_its_pin_and_two_sources_give_one_cell() {
    let (root, one, two) = two_checkouts();
    let commit = git(&one, &["rev-parse", "v1"]).trim().to_owned();
    let a = resolve(vec![("skills.demo", skill(&one))], vec![], root.path())
        .await
        .expect("resolves");
    let b = resolve(vec![("skills.demo", skill(&two))], vec![], root.path())
        .await
        .expect("resolves");
    let file = Digest::of_bytes(b"# skill\n");
    let tree = Digest::of_canonical(&json!({"context": [{"path": "SKILL.md", "digest": file}]}))
        .expect("canonical");
    assert_eq!(
        value_at(&a, "skills.demo"),
        &json!({"path": ".claude/skills/demo", "digest": tree, "commit": commit, "tag": "v1"})
    );
    assert_eq!(comparable(&a).digest(), comparable(&b).digest());
    let from = |r: &Resolution| {
        let entry = r
            .sources
            .iter()
            .find(|e| e.path().as_str() == "skills.demo")
            .expect("a source");
        serde_json::to_value(entry).expect("JSON")["source"]["from"].clone()
    };
    assert_eq!(from(&a), json!(one.to_str().expect("UTF-8")));
    assert_eq!(from(&b), json!(two.to_str().expect("UTF-8")));
}

/// Guards: gate 1 — a reference with neither tag nor commit, to a directory with no git or to a
/// checkout, is read as it stands: a digest and no commit; a value given by `--set` is pinned too.
/// Oracle: the digest is the canonical JSON of the one file written by hand.
/// Bite: let the file layer's table win over the derived pin.
#[tokio::test]
async fn a_directory_as_it_stands_and_a_set_value_are_pinned() {
    let root = tempfile::tempdir().expect("a temp dir");
    let plain = root.path().join("plain");
    std::fs::create_dir_all(&plain).expect("a directory");
    std::fs::write(plain.join("AGENTS.md"), "be brief\n").expect("a file");
    let digest = Digest::of_bytes(b"be brief\n");
    let tree = Digest::of_canonical(&json!({"context": [{"path": "AGENTS.md", "digest": digest}]}))
        .expect("canonical");
    let reference = json!({"source": "plain"});
    let set = resolve(
        vec![],
        vec![("skills.plain", reference.clone())],
        root.path(),
    )
    .await
    .expect("resolves");
    assert_eq!(value_at(&set, "skills.plain"), &json!({"digest": tree}));
    let written = resolve(vec![("skills.plain", reference)], vec![], root.path())
        .await
        .expect("resolves");
    assert_eq!(value_at(&written, "skills.plain"), &json!({"digest": tree}));
    let file = resolve(
        vec![(
            "instructions.workspace",
            json!({"source": "plain", "path": "AGENTS.md"}),
        )],
        vec![],
        root.path(),
    )
    .await
    .expect("a file reference resolves");
    assert_eq!(
        value_at(&file, "instructions.workspace"),
        &json!({"path": "AGENTS.md", "digest": digest})
    );
}

/// Guards: R2 — a reference whose `source` has a URL scheme is refused as
/// `config.reference_source_not_local`, and a `ref:` entry with no reference at its path as
/// `config.reference_absent`.
/// Oracle: the codes of `docs/contract/codes.toml`, written by hand.
/// Bite: join the URL under the experiment's directory instead of leaving it as written.
#[tokio::test]
async fn a_url_source_and_an_absent_reference_are_refused() {
    let root = tempfile::tempdir().expect("a temp dir");
    let url = resolve(
        vec![(
            "skills.demo",
            json!({"source": "https://example.com/r.git"}),
        )],
        vec![],
        root.path(),
    )
    .await
    .expect_err("a URL is refused");
    assert!(
        matches!(
            url,
            ResolveError::Reference(ReferenceRefusal::NotLocal { .. })
        ),
        "{url:?}"
    );
    let absent = resolve(
        vec![("isolation.build.context", json!("ref:skills.nope/ctx"))],
        vec![],
        root.path(),
    )
    .await
    .expect_err("no reference is held there");
    assert!(
        matches!(
            absent,
            ResolveError::Reference(ReferenceRefusal::Absent { .. })
        ),
        "{absent:?}"
    );
}

/// Guards: gate 5 — ground truth scans every referenced file and tree: an evaluator-only input
/// whose bytes sit in a referenced instructions file is refused with the place.
/// Oracle: the digest of the bytes `secret\n`, as `shasum -a 256` gives it.
/// Bite: scan the skill tree only.
#[tokio::test]
async fn ground_truth_in_a_referenced_file_is_refused() {
    let root = tempfile::tempdir().expect("a temp dir");
    let dir = root.path().join("cfg");
    std::fs::create_dir_all(&dir).expect("a directory");
    std::fs::write(dir.join("AGENTS.md"), "secret\n").expect("a file");
    let truth = GroundTruth::new(vec![TruthFile {
        kind: "truth".to_owned(),
        path: "gt.txt".to_owned(),
        digest: Digest::of_bytes(b"secret\n"),
    }]);
    let pins = Arc::new(PinStore::new(supervisor()));
    let step = GroundTruthStep::new(
        truth,
        supervisor(),
        SkillTree::new(".claude/skills", ".claude/skills"),
    )
    .expect("a step")
    .with_pins(Arc::clone(&pins));
    let file = FileValues::new(vec![(
        fp("instructions.workspace"),
        js(json!({"source": "cfg", "path": "AGENTS.md"})),
    )])
    .relative_to(root.path())
    .expect("paths");
    let refused = Resolver::new(config(root.path()))
        .register(Box::new(ReferencePinStep::new(pins).expect("a step")))
        .expect("registers")
        .register(Box::new(step))
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(file))
        .await
        .expect_err("the referenced file holds the ground truth");
    let text = refused.to_string();
    assert!(
        matches!(refused, ResolveError::GroundTruth(_))
            && text.contains("instructions.workspace")
            && text.contains("gt.txt"),
        "{text}"
    );
}
