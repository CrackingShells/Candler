#![cfg(test)]
//! Guards for executing a run: the table of how a run ends, and the order in which a run is
//! sealed. The expected values are literals or recorded files; the tests import neither the
//! store's layout nor the experiment paths.

use crate::support;
use candler_test_std::oracle::file_list;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use candler_core::runner::exec::seal::{
    RawStreamFile, SealProgress, SealStep, seal_run, seal_run_observed,
};
use candler_core::store::run::{Existing, RunWriter};
use candler_core::store::{Store, StoreError};
use candler_schemas::execution::RunTree;
use candler_schemas::primitives::Digest;
use candler_schemas::raw::StreamName;
use candler_schemas::trace::TraceFile;
use candler_test_core::fixtures::manifest::plain;
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::json;
use sha2::Digest as _;
use tempfile::TempDir;

/// A workspace in `dir` of one output file, and the run tree that names it with the digest of its
/// bytes taken by `sha2`; returns the tree and the hex of that digest.
fn workspace_tree(dir: &Path) -> (RunTree, String) {
    let bytes = b"an output of the agent\n";
    fs::write(dir.join("a.txt"), bytes).expect("write the output");
    let mut hex = String::new();
    for byte in sha2::Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").expect("write to a string");
    }
    let digest = Digest::from_hex(&hex).expect("a digest");
    let tree = serde_json::from_value(json!({
        "schema": "run-tree/1",
        "entries": [{"kind": "file", "path": "a.txt", "sha256": digest.to_string(), "executable": false}]
    }))
    .expect("a run tree");
    (tree, hex)
}

/// Whether the store under `root` holds the blob of `hex`.
fn has_blob(root: &Path, hex: &str) -> bool {
    let name = format!("blobs/{hex}");
    file_list(root)
        .iter()
        .any(|path| path.ends_with(name.as_str())) // BORROW: explicit .as_str()
}

/// A trace file of one session and one event.
fn trace() -> TraceFile {
    let lines = [
        r#"{"kind":"header","schema":"normalised-trace/1","reader":"claude-code-reader@0.1.0","raw":[{"stream":"stdout","digest":"sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}]}"#,
        r#"{"kind":"session","id":"root-1","source":{"harness":"claude-code","harness_version":"2.1.0","reader":"claude-code-reader","reader_version":"0.1.0"},"model":"claude-opus-4","started_at":"2026-11-05T10:00:00Z","ended_by":{"kind":"cap","cap":"turns"},"raw_ref":{"stream":"stdout","frame":0}}"#,
        r#"{"kind":"event","session":"root-1","event":{"seq":0,"kind":{"kind":"user_message","text":"hi"},"raw_ref":{"stream":"stdout","frame":0},"ext":{}}}"#,
    ];
    let mut text = lines.join("\n");
    text.push('\n');
    TraceFile::read(text.as_bytes()).expect("a trace file")
}

/// A finished `.gz` in `dir`, with the digest of its bytes taken by `sha2`.
fn gz_file(dir: &Path) -> (PathBuf, Digest) {
    let path = dir.join("stdout.gz");
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(b"{\"kind\":\"header\"}\n{\"kind\":\"frame\"}\n")
        .expect("gzip");
    let bytes = encoder.finish().expect("gzip");
    fs::write(&path, &bytes).expect("write the gz");
    let mut hex = String::new();
    for byte in sha2::Sha256::digest(&bytes) {
        write!(hex, "{byte:02x}").expect("write to a string");
    }
    (path, Digest::from_hex(&hex).expect("a digest"))
}

/// The regular files under `root`, by `/`-separated path relative to the run directory, which is
/// the one that holds `manifest.json`.
fn run_files(root: &Path) -> BTreeSet<String> {
    let all = file_list(root);
    let Some(manifest) = all.iter().find(|name| name.ends_with("/manifest.json")) else {
        return BTreeSet::new();
    };
    let prefix = manifest.trim_end_matches("manifest.json").to_owned(); // BORROW: owned run directory prefix
    all.iter()
        .filter_map(|name| name.strip_prefix(prefix.as_str()).map(str::to_owned)) // BORROW: owned names below the run directory
        .collect()
}

/// Guards: B30, the sealed layout and `run.done` last: a seal stopped after any step leaves exactly
/// the files of the steps that ran and no `run.done`; a full seal stores the blob of each file of
/// the tree first, then writes the manifest, the tree, the raw stream and the trace before
/// `run.done`, and the run directory holds only names of the layout. The blobs come first (S1) so
/// a run with `run.done` never names a blob the store lacks, and a seal stopped at the blob step
/// adds only content-addressed blobs, which are not records of the run (I11). An output whose
/// bytes changed after the tree was taken fails the seal, which leaves no `tree.json` and no
/// `run.done`.
/// Oracle: the step order and the layout, hand-written from R01 section Run store and
/// 00-architecture section 7 (manifest.json, run.done, raw/, trace.jsonl, tree.json, workspace/,
/// home/); a run that holds a canary is the positive control of the scan, and the sealed run is scanned
/// for the temporary root, the needle the leaf names.
/// Bite: write `run.done`
/// before `tree.json`; leave the blob step out; store the blob without the tree's digest.
#[test]
fn b30_sealed_layout_and_done_last() {
    // Files present once each step has run, in order (the layout names, relative to the run).
    let after = [
        (SealStep::Blob, vec!["manifest.json"]),
        (SealStep::Manifest, vec!["manifest.json"]),
        (SealStep::Tree, vec!["manifest.json", "tree.json"]),
        (
            SealStep::Raw,
            vec!["manifest.json", "raw/stdout.jsonl.gz", "tree.json"],
        ),
        (
            SealStep::Trace,
            vec![
                "manifest.json",
                "raw/stdout.jsonl.gz",
                "trace.jsonl",
                "tree.json",
            ],
        ),
    ];
    let stdout: StreamName = "stdout".parse().expect("a stream name");
    for (halt, files) in &after {
        let root = TempDir::new().expect("a temporary root");
        let scratch = TempDir::new().expect("a scratch directory");
        let store = Store::init(root.path()).expect("init");
        let manifest = plain();
        let writer = RunWriter::create(&store, &manifest, Existing::Refuse).expect("create");
        let (gz, digest) = gz_file(scratch.path());
        let raw = [RawStreamFile::new(stdout.clone(), gz, digest)]; // BORROW: the file owns its stream name
        let workspace = TempDir::new().expect("a workspace");
        let (tree, hex) = workspace_tree(workspace.path());
        let progress = seal_run_observed(
            writer,
            workspace.path(),
            &manifest,
            &tree,
            &raw,
            &trace(),
            |step| {
                if step == *halt {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            },
        )
        .expect("a seal halted by the observer");
        assert_eq!(progress, SealProgress::Halted(*halt));
        let want: BTreeSet<String> = files.iter().map(|name| (*name).to_owned()).collect(); // BORROW: owned names
        assert_eq!(run_files(root.path()), want, "files after {halt:?}");
        assert!(
            has_blob(root.path(), &hex),
            "the output's blob after {halt:?}"
        );
    }
    // An output changed after its tree was taken: the seal fails at the blob step, and the run
    // holds only the manifest `create` wrote.
    {
        let root = TempDir::new().expect("a temporary root");
        let scratch = TempDir::new().expect("a scratch directory");
        let store = Store::init(root.path()).expect("init");
        let manifest = plain();
        let writer = RunWriter::create(&store, &manifest, Existing::Refuse).expect("create");
        let (gz, digest) = gz_file(scratch.path());
        let raw = [RawStreamFile::new(stdout.clone(), gz, digest)]; // BORROW: the file owns its stream name
        let workspace = TempDir::new().expect("a workspace");
        let (tree, hex) = workspace_tree(workspace.path());
        fs::write(workspace.path().join("a.txt"), "changed").expect("change the output");
        let failed = seal_run(writer, workspace.path(), &manifest, &tree, &raw, &trace());
        assert!(
            matches!(failed, Err(StoreError::DigestMismatch { .. })),
            "a changed output fails the seal: {failed:?}"
        );
        assert!(
            run_files(root.path()) == BTreeSet::from(["manifest.json".to_owned()]), // BORROW: owned name
            "the run is left unsealed"
        );
        assert!(
            !has_blob(root.path(), &hex),
            "no blob under the tree's digest"
        );
    }
    let root = TempDir::new().expect("a temporary root");
    let scratch = TempDir::new().expect("a scratch directory");
    let store = Store::init(root.path()).expect("init");
    let manifest = plain();
    let writer = RunWriter::create(&store, &manifest, Existing::Refuse).expect("create");
    let (gz, digest) = gz_file(scratch.path());
    let raw = [RawStreamFile::new(stdout, gz, digest)];
    let workspace = TempDir::new().expect("a workspace");
    let (tree, hex) = workspace_tree(workspace.path());
    let mut steps = Vec::new();
    let mut done_early = false;
    let progress = seal_run_observed(
        writer,
        workspace.path(),
        &manifest,
        &tree,
        &raw,
        &trace(),
        |step| {
            if step != SealStep::Done && run_files(root.path()).contains("run.done") {
                done_early = true;
            }
            steps.push(step);
            ControlFlow::Continue(())
        },
    )
    .expect("a full seal");
    assert_eq!(progress, SealProgress::Sealed);
    assert_eq!(
        steps,
        [
            SealStep::Blob,
            SealStep::Manifest,
            SealStep::Tree,
            SealStep::Raw,
            SealStep::Trace,
            SealStep::Done
        ]
    );
    assert!(!done_early, "run.done was written before the last step");
    let sealed = run_files(root.path());
    // R01's literal list: a full seal holds exactly these files (workspace and home hold none here).
    let literal: BTreeSet<String> = [
        "manifest.json",
        "raw/stdout.jsonl.gz",
        "run.done",
        "trace.jsonl",
        "tree.json",
    ]
    .iter()
    .map(|name| (*name).to_owned()) // BORROW: owned names
    .collect();
    assert_eq!(sealed, literal, "the full seal equals R01's list");
    assert!(
        has_blob(root.path(), &hex),
        "the full seal stores the output's blob"
    );
    // The scan: a canary written into a scratch directory is found (positive control), and the
    // sealed run holds none.
    let needle = "CANDLER-B30-CANARY";
    let control = TempDir::new().expect("a control directory");
    fs::write(control.path().join("probe.txt"), needle).expect("write the control");
    let found = support::scan(control.path(), needle).expect("scan the control");
    assert_eq!(found.hits.len(), 1, "the positive control is found");
    let root_text = root.path().to_str().expect("a UTF-8 temporary root");
    support::assert_clean(root.path(), root_text);
}
