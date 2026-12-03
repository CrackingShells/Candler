#![cfg(test)]
//! Guards for `reference_pin@1`: a reference becomes its pin, and the source it was read from
//! stays out of what the cell hashes.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use candler_core::isolation::image::{
    BuildSetting, ImageError, ImageService, LockDigest, LockRequest,
};
use candler_core::isolation::model::{ImageId, ImageRef};
use candler_core::resolve::config::{Config, UserConfig};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::{
    PreflightError, PreflightStep, ResolveContext, ResolveError, Resolver, StepReport,
};
use candler_core::resolve::reference::PinStore;
use candler_core::resolve::steps::ground_truth::{GroundTruth, GroundTruthStep, TruthFile};
use candler_core::resolve::steps::image::ImageIdStep;
use candler_core::resolve::steps::reference_pin::{ReferencePinStep, ReferenceRefusal};
use candler_core::resolve::steps::{M2bServices, register_m2b_steps};
use candler_core::runner::references::{Resolved, resolve_each};
use candler_core::supervise::{EventSink, Supervisor};
use candler_schemas::execution::{Comparable, EventPayload, ExperimentFile};
use candler_schemas::primitives::{Digest, FieldPath, NameToken, RunKey};
use candler_schemas::refusal::Refusal;
use candler_schemas::values::{JsonValue, ResolvedValue};
use futures::future::BoxFuture;
use serde_json::{Value, json};
use std::sync::Mutex;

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
    // `--set` values are read against the working directory, as `request_settings` does
    for (path, value) in explicit {
        let located = FileValues::new(vec![(fp(path), js(value))])
            .relative_to(cwd)
            .expect("paths");
        for (path, value) in located.values {
            input = input.explicit(path, value);
        }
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

/// Resolves `values` through the steps `candler run` registers (`register_m2b_steps`), over one
/// store and a ground truth that holds a file, so a raw reference left in the cell would be
/// refused by the ground truth too.
async fn production(values: Vec<(&str, Value)>, cwd: &Path) -> Result<Resolution, ResolveError> {
    let pins = Arc::new(PinStore::new(supervisor()));
    let services = M2bServices {
        supervisor: supervisor(),
        pins: Arc::clone(&pins),
        images: Arc::new(Recorder(Arc::default())),
        harness_supported: semver::VersionReq::STAR,
        session_capable: false,
    };
    let truth = GroundTruth::new(vec![TruthFile {
        kind: "truth".to_owned(),
        path: "gt.txt".to_owned(),
        digest: Digest::of_bytes(b"secret\n"),
    }]);
    let gate = GroundTruthStep::new(truth, pins).expect("a step");
    let file = FileValues::new(values.into_iter().map(|(p, v)| (fp(p), js(v))).collect())
        .relative_to(cwd)
        .expect("paths");
    register_m2b_steps(Resolver::new(config(cwd)), &services, gate)
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(file))
        .await
}

/// Guards: the question `skill_tree@1` asked and the reference form still owes — does the pinned
/// commit hold the referenced path? A reference whose `path` is absent at its tag's commit is
/// refused as `resolve.preflight_failed`, and the message names the path and the commit. This
/// row replaces the `skill_tree@1` check that left with the typed root.
/// Oracle: `git rev-parse v1` in the checkout, whose tree holds `.claude/skills/demo` and nothing
/// at `.claude/skills/missing`; the code is the registered row of `codes.toml`, written by hand.
/// Bite: leave the archive's failure unread, so the missing path pins an empty tree.
#[tokio::test]
async fn a_path_absent_at_the_pinned_commit_is_refused() {
    let (root, one, _two) = two_checkouts();
    let commit = git(&one, &["rev-parse", "v1"]).trim().to_owned();
    let missing = json!({
        "source": one.to_str().expect("UTF-8"),
        "path": ".claude/skills/missing",
        "tag": "v1"
    });
    let refused = resolve(vec![("skills.demo", missing)], vec![], root.path())
        .await
        .expect_err("refused");
    assert_eq!(
        refused.code().as_str(),
        "resolve.preflight_failed",
        "{refused}"
    );
    let text = refused.to_string();
    assert!(
        text.contains(".claude/skills/missing") && text.contains(&commit),
        "the message names the path and the commit: {text}"
    );
}

/// Guards: R2 — a reference whose `source` has a URL scheme is refused as
/// `config.reference_source_not_local`, and a `ref:` entry with no reference at its path as
/// `config.reference_absent`; through the pin step alone and through the production composition,
/// each as the one refusal (no second failure from a later step).
/// Oracle: the codes of `docs/contract/codes.toml`, written by hand.
/// Bite: join the URL under the experiment's directory instead of leaving it as written; make the
/// pin step no gate, so the ground truth refuses the raw table too.
#[tokio::test]
async fn a_url_source_and_an_absent_reference_are_refused() {
    let root = tempfile::tempdir().expect("a temp dir");
    let url = || {
        vec![(
            "skills.demo",
            json!({"source": "https://example.com/r.git"}),
        )]
    };
    let absent = || vec![("isolation.build.context", json!("ref:skills.nope/ctx"))];
    for (alone, whole) in [
        (
            resolve(url(), vec![], root.path()).await,
            production(url(), root.path()).await,
        ),
        (
            resolve(absent(), vec![], root.path()).await,
            production(absent(), root.path()).await,
        ),
    ] {
        for refused in [alone, whole] {
            let refused = refused.expect_err("refused");
            assert_eq!(
                refused.code().as_str(),
                if matches!(
                    refused,
                    ResolveError::Reference(ReferenceRefusal::NotLocal { .. })
                ) {
                    "config.reference_source_not_local"
                } else {
                    "config.reference_absent"
                },
                "{refused}"
            );
            assert!(matches!(refused, ResolveError::Reference(_)), "{refused:?}");
        }
    }
    let url = production(url(), root.path()).await.expect_err("refused");
    assert!(
        matches!(
            url,
            ResolveError::Reference(ReferenceRefusal::NotLocal { .. })
        ),
        "{url:?}"
    );
    let absent = production(absent(), root.path())
        .await
        .expect_err("refused");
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
    let step = GroundTruthStep::new(truth, Arc::clone(&pins)).expect("a step");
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
    assert!(
        matches!(refused, ResolveError::GroundTruth(_)),
        "{refused:?}"
    );
    assert!(
        refused.to_string().contains(
            "evaluator-only input `truth` (gt.txt) has the bytes of `AGENTS.md` in the reference at `instructions.workspace`"
        ),
        "{refused}"
    );
}

/// The name and bytes of each lock source an image service was asked for.
type Asked = Vec<(String, Vec<u8>)>;

/// Records the sources of the lock it is asked for.
struct Recorder(Arc<Mutex<Asked>>);

impl ImageService for Recorder {
    fn lock<'a>(&'a self, request: &'a LockRequest) -> BoxFuture<'a, Result<Vec<u8>, ImageError>> {
        let mut held = self.0.lock().expect("the record");
        for source in &request.sources {
            held.push((source.name.clone(), source.bytes.clone())); // BORROW: the record owns its entries
        }
        Box::pin(async { Ok(b"lock\n".to_vec()) })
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

/// Resolves `values` through the pin step and the image step, and returns the lock sources the
/// image service was asked for.
async fn requirements(
    values: Vec<(&str, Value)>,
    cwd: &Path,
) -> (Result<Resolution, ResolveError>, Asked) {
    let pins = Arc::new(PinStore::new(supervisor()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let image = ImageIdStep::new(
        // TRAIT_OBJECT: the image service is a recording fake
        Arc::new(Recorder(Arc::clone(&asked))),
        Arc::clone(&pins),
    )
    .expect("a step");
    let file = FileValues::new(values.into_iter().map(|(p, v)| (fp(p), js(v))).collect())
        .relative_to(cwd)
        .expect("paths");
    let outcome = Resolver::new(config(cwd))
        .register(Box::new(ReferencePinStep::new(pins).expect("a step")))
        .expect("registers")
        .register(Box::new(image))
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(file))
        .await;
    let found = asked.lock().expect("the record").clone(); // BORROW: the caller owns the sources
    (outcome, found)
}

/// Guards: gate 4 — a `ref:` requirement is a file of the reference's extraction, read once: its
/// bytes reach the lock; a directory, a link, a file past the size cap, a subpath into a
/// single-file reference and a path with no reference are each refused with a message that says
/// why.
/// Oracle: the bytes written by hand; the cap is the 1 MiB `show_file` reads.
/// Bite: read the requirement with `tokio::fs::read` and no check.
#[tokio::test]
async fn a_ref_requirement_is_a_bounded_regular_file() {
    let root = tempfile::tempdir().expect("a temp dir");
    let cfg = root.path().join("cfg");
    std::fs::create_dir_all(cfg.join("req/sub")).expect("a directory");
    std::fs::write(cfg.join("req/requirements.in"), "pkg==1\n").expect("a file");
    std::fs::write(cfg.join("big.in"), vec![b'x'; 1024 * 1024 + 1]).expect("a file");
    std::os::unix::fs::symlink("req/requirements.in", cfg.join("link.in")).expect("a link");
    std::fs::write(cfg.join("AGENTS.md"), "x\n").expect("a file");
    let held = [
        ("skills.cfg", json!({"source": "cfg"})),
        (
            "instructions.workspace",
            json!({"source": "cfg", "path": "AGENTS.md"}),
        ),
    ];
    let with = |entry: &str| {
        let mut values = held.to_vec();
        values.push(("isolation.build.requirements", json!([entry])));
        values
    };
    let (outcome, sources) =
        requirements(with("ref:skills.cfg/req/requirements.in"), root.path()).await;
    outcome.expect("a file of the extraction is read");
    assert_eq!(
        sources,
        vec![("requirements.in".to_owned(), b"pkg==1\n".to_vec())]
    );
    for (entry, said) in [
        ("ref:skills.cfg/req/sub", "is a directory"),
        ("ref:skills.cfg/link.in", "not a regular file"),
        ("ref:skills.cfg/big.in", "larger than"),
        ("ref:instructions.workspace/x", "single file"),
    ] {
        let (outcome, _) = requirements(with(entry), root.path()).await;
        let text = outcome.expect_err("refused").to_string();
        assert!(text.contains(said), "{entry}: {text}");
    }
    let (outcome, _) = requirements(with("ref:skills.zzz/x"), root.path()).await;
    let text = outcome.expect_err("refused").to_string();
    assert!(
        text.contains("set a reference table at `skills.zzz`"),
        "no reference at the path: {text}"
    );
}

/// Guards: a `--set` reference and the same reference written in the file, from the same working
/// directory with `../` in the source, are one pin from one normalised source, each read through
/// `FileValues::relative_to` (the step no longer joins a source to the working directory).
/// Oracle: the directory written by hand; the expected source is its absolute path.
/// Bite: join the source to the working directory without normalising it.
#[tokio::test]
async fn the_set_route_and_the_file_route_give_one_pin() {
    let root = tempfile::tempdir().expect("a temp dir");
    let plain = root.path().join("plain");
    std::fs::create_dir_all(root.path().join("sub")).expect("a directory");
    std::fs::create_dir_all(&plain).expect("a directory");
    std::fs::write(plain.join("A.md"), "a\n").expect("a file");
    let cwd = root.path().join("sub");
    let reference = json!({"source": "../plain"});
    let set = resolve(vec![], vec![("skills.p", reference.clone())], &cwd)
        .await
        .expect("resolves");
    let written = resolve(vec![("skills.p", reference)], vec![], &cwd)
        .await
        .expect("resolves");
    assert_eq!(value_at(&set, "skills.p"), value_at(&written, "skills.p"));
    for resolution in [&set, &written] {
        let entry = resolution
            .sources
            .iter()
            .find(|e| e.path().as_str() == "skills.p")
            .expect("a source");
        assert_eq!(
            serde_json::to_value(entry).expect("JSON")["source"]["from"],
            json!(plain.to_str().expect("UTF-8"))
        );
    }
}

/// Guards: the production route of the ground truth — the pin step pins the reference at
/// `skills.<name>`, and the ground truth reads that pin's extraction from the shared store, naming
/// the file and the reference.
/// Oracle: the digest of `# skill\n`, the one file of the skill at `v1`, written by hand.
/// Bite: scan only the working tree, so the pin is not read.
#[tokio::test]
async fn ground_truth_reads_the_pin_the_pin_step_made() {
    let (root, one, _two) = two_checkouts();
    let pins = Arc::new(PinStore::new(supervisor()));
    let truth = GroundTruth::new(vec![TruthFile {
        kind: "truth".to_owned(),
        path: "gt.txt".to_owned(),
        digest: Digest::of_bytes(b"# skill\n"),
    }]);
    let file = FileValues::new(vec![(fp("skills.demo"), js(skill(&one)))])
        .relative_to(root.path())
        .expect("paths");
    let refused = Resolver::new(config(root.path()))
        .register(Box::new(
            ReferencePinStep::new(Arc::clone(&pins)).expect("a step"),
        ))
        .expect("registers")
        .register(Box::new(GroundTruthStep::new(truth, pins).expect("a step")))
        .expect("registers")
        .resolve(ResolveInput::new(Vec::new()).file(file))
        .await
        .expect_err("the skill holds the ground truth");
    assert!(
        matches!(refused, ResolveError::GroundTruth(_)),
        "{refused:?}"
    );
    assert!(
        refused.to_string().contains(
            "evaluator-only input `truth` (gt.txt) has the bytes of `.claude/skills/demo/SKILL.md` in the reference at `skills.demo`"
        ),
        "{refused}"
    );
}

/// Drops every event.
pub(crate) struct Silent;

impl EventSink for Silent {
    fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
}

pub(crate) fn fp(text: &str) -> FieldPath {
    text.parse().expect("a field path")
}

pub(crate) fn js(value: Value) -> JsonValue {
    JsonValue::new(value).expect("a JSON value")
}

/// Derives the typed roots that no step of the test derives.
pub(crate) struct OtherRoots {
    pub(crate) name: NameToken,
}

impl PreflightStep for OtherRoots {
    fn name<'a>(&'a self) -> &'a NameToken {
        &self.name
    }

    fn run(
        &self,
        _ctx: Arc<ResolveContext>,
    ) -> BoxFuture<'static, Result<StepReport, PreflightError>> {
        let digest = format!("sha256:{}", "a".repeat(64));
        let report = StepReport::new(self.name.clone())
            .derive(
                fp("harness"),
                js(json!({"name": "claude-code", "version": "2.0.0"})),
            )
            .derive(
                fp("inputs"),
                js(json!([{"kind": "build_inputs", "digest": digest}])),
            )
            .derive(
                fp("environments"),
                js(json!([{"plugin": "p@1.0.0", "lock_digest": digest}])),
            );
        Box::pin(async move { Ok(report) })
    }
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .expect("UTF-8")
        .trim()
        .to_owned()
}

pub(crate) fn comparable(resolution: &Resolution) -> Comparable {
    let settings: Vec<FieldPath> = resolution
        .settings
        .iter()
        .map(|setting| setting.path().clone())
        .collect();
    Comparable::from_resolution(&resolution.values, &resolution.sources, &settings)
        .expect("a cell")
        .0
}

/// Two checkouts of one commit: the original and a clone of it.
pub(crate) fn two_checkouts() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("a temp dir");
    let one = root.path().join("one");
    std::fs::create_dir_all(&one).expect("a directory");
    git(&one, &["init", "-q"]);
    std::fs::create_dir_all(one.join(".claude/skills/demo")).expect("a directory");
    std::fs::write(one.join(".claude/skills/demo/SKILL.md"), "# skill\n").expect("a file");
    git(&one, &["add", "."]);
    git(&one, &["commit", "-q", "-m", "skill"]);
    git(&one, &["tag", "v1"]);
    git(&one, &["rm", "-q", "-r", ".claude"]);
    std::fs::write(one.join("README.md"), "no skills\n").expect("a file");
    git(&one, &["add", "."]);
    git(&one, &["commit", "-q", "-m", "no skill tree"]);
    git(&one, &["tag", "bare"]);
    let two = root.path().join("two");
    let out = Command::new("git")
        .arg("clone")
        .arg("-q")
        .arg(&one)
        .arg(&two)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "{out:?}");
    (root, one, two)
}

/// Guards: the resolver's walk and the planner's are one: a member of the whole table
/// `instructions.global` is a reference at `instructions.global.<harness>` and is pinned.
/// Oracle: the digest of `# skill\n`, as written by hand into the checkout.
/// Bite: stop the walk at `takes_reference(path)`, and no member is pinned.
#[tokio::test]
async fn a_member_of_a_whole_instructions_table_is_pinned() {
    let (root, one, _) = two_checkouts();
    let table = json!({"claude-code": skill(&one)});
    let held = resolve(vec![("instructions.global", table)], vec![], root.path())
        .await
        .expect("resolves");
    let pin = value_at(&held, "instructions.global.claude-code");
    assert_eq!(pin["tag"], json!("v1"), "the member is its pin: {pin}");
    assert!(pin.get("source").is_none(), "no source in the pin: {pin}");
}

/// Resolves an experiment whose factor `skills.cfg` has two levels, two directories that hold one
/// `req.in` each, and whose build requirements name `ref:skills.cfg/req.in`, as `candler run`
/// does: once for each level. Returns the resolutions, the two sources and what the image
/// service was asked to lock.
async fn two_levels_with_a_ref_entry() -> (tempfile::TempDir, Vec<Resolved>, [String; 2], Asked) {
    let root = tempfile::tempdir().expect("a temp dir");
    let dir = root.path().to_path_buf();
    for (name, text) in [("cfg_a", "a==1\n"), ("cfg_b", "b==2\n")] {
        std::fs::create_dir_all(dir.join(name)).expect("a directory");
        std::fs::write(dir.join(name).join("req.in"), text).expect("a file");
    }
    let file = ExperimentFile::from_toml_str(
        "schema = \"experiment/1\"\nreplicates = 1\n\n[[factors]]\npath = \"skills.cfg\"\nlevels = [{source = \"cfg_a\"}, {source = \"cfg_b\"}]\n\n[fixed]\n\"isolation.build.requirements\" = [\"ref:skills.cfg/req.in\"]\n\n[budget.per_run]\nwall_s = 5\n\n[harness]\nname = \"claude-code\"\n",
    )
    .expect("an experiment file");
    let pins = Arc::new(PinStore::new(supervisor()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let image = ImageIdStep::new(
        // TRAIT_OBJECT: the image service is a recording fake
        Arc::new(Recorder(Arc::clone(&asked))),
        Arc::clone(&pins),
    )
    .expect("a step");
    let resolver = Resolver::new(config(&dir))
        .register(Box::new(ReferencePinStep::new(pins).expect("a step")))
        .expect("registers")
        .register(Box::new(image))
        .expect("registers");
    let fixed = FileValues::new(
        file.fixed()
            .iter()
            .map(|(path, value)| (path.clone(), value.clone())) // BORROW: the input owns its paths and values
            .collect(),
    )
    .relative_to(&dir)
    .expect("paths");
    let input = ResolveInput::new(Vec::new()).file(fixed);
    let each = resolve_each(&file, &dir, &resolver, &input)
        .await
        .expect("each level resolves");
    let sources = ["cfg_a", "cfg_b"].map(|name| dir.join(name).display().to_string());
    let asked = asked.lock().expect("the record").clone(); // BORROW: the caller owns the sources
    (root, each, sources, asked)
}

/// Guards: a factor-level reference is resolved with its cell: each level's `sources[]` entry
/// names the reference's own source, as a fixed reference's does.
/// Oracle: the absolute directories written above, one for each level.
/// Bite: pin the levels after the resolver, and no resolution holds the level's source.
#[tokio::test]
async fn a_factor_level_reference_has_its_own_source() {
    let (_root, resolved, sources, _) = two_levels_with_a_ref_entry().await;
    let from = |held: &Resolved| {
        let entry = held
            .resolution
            .sources
            .iter()
            .find(|entry| entry.path().as_str() == "skills.cfg")
            .expect("a source entry at the reference");
        serde_json::to_value(entry).expect("JSON")["source"]["from"].clone()
    };
    let found: Vec<Value> = resolved.iter().map(from).collect();
    assert_eq!(found, [json!(sources[0]), json!(sources[1])]);
}

/// Guards: a `ref:` build entry that names a factor-level reference builds from that level's
/// extraction: the lock is asked for each level's file, not refused with "the cell holds none".
/// Oracle: the two bytes written above, `a==1` and `b==2`.
/// Bite: resolve once over the fixed values, and the entry names no reference.
#[tokio::test]
async fn a_ref_entry_builds_from_a_factor_level_reference() {
    let (_root, _, _, asked) = two_levels_with_a_ref_entry().await;
    assert_eq!(
        asked,
        vec![
            ("req.in".to_owned(), b"a==1\n".to_vec()),
            ("req.in".to_owned(), b"b==2\n".to_vec())
        ]
    );
}
