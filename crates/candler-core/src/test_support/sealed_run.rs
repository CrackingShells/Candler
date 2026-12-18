//! Sealed runs for the unit tests that read what a run stored. Each seals through the runner's own
//! `seal_run` and the store's `RunWriter`, so a gap in those steps shows in every test that reads
//! the result. In-crate only.

use std::fs;
use std::path::Path;
use std::str::FromStr as _;

use candler_schemas::execution::{RunManifest, RunTree, TreeEntry};
use candler_schemas::primitives::{Digest, NameVersion, RelPath, RunKey};
use candler_schemas::trace::{TraceFile, TraceHeader};

use crate::runner::exec::seal::seal_run;
use crate::store::Store;
use crate::store::run::{Existing, RunWriter};

/// A trace of no session: the header alone.
fn empty_trace() -> TraceFile {
    let reader: NameVersion = "claude-code-reader@0.1.0".parse().expect("a reader");
    TraceFile::new(TraceHeader::new(reader, Vec::new()), Vec::new(), Vec::new())
        .expect("a trace file")
}

/// Seals `manifest` over the files of `tree` read below `workspace`, as the runner does.
fn seal_files(store: &Store, manifest: &RunManifest, workspace: &Path, tree: &RunTree) {
    let writer = RunWriter::create(store, manifest, Existing::Refuse)
        .unwrap_or_else(|e| panic!("run {} starts: {e}", manifest.run()));
    seal_run(writer, workspace, manifest, tree, &[], &empty_trace())
        .unwrap_or_else(|e| panic!("run {} seals: {e}", manifest.run()));
}

/// One file the agent left in its workspace.
pub(crate) struct File {
    pub(crate) path: &'static str,
    pub(crate) bytes: &'static [u8],
}

/// Seals a new run beside `template`, whose manifest it copies with `attempt`, over a workspace
/// that holds exactly `files`, and returns its key. The runner's `seal_run` stores each file as a
/// blob, then writes the manifest, the tree and `run.done`.
pub(crate) fn seal_workspace(
    store: &Store,
    template: &RunKey,
    attempt: u32,
    files: &[File],
) -> RunKey {
    let mut manifest = serde_json::to_value(store.read_manifest(template).expect("the manifest"))
        .expect("a manifest serialises");
    *manifest
        .pointer_mut("/run/attempt")
        .expect("the manifest names an attempt") = attempt.into();
    let manifest: RunManifest = serde_json::from_value(manifest).expect("a manifest reads");

    let workspace = tempfile::tempdir().expect("a workspace");
    let mut tree = RunTree::builder();
    for file in files {
        let at = workspace.path().join(file.path);
        fs::create_dir_all(at.parent().expect("a parent")).expect("a directory");
        fs::write(&at, file.bytes).expect("a file writes");
        tree = tree.entry(TreeEntry::file(
            RelPath::from_str(file.path).expect("a path"),
            Digest::of_bytes(file.bytes),
            false,
        ));
    }
    let key = manifest.run().clone();
    seal_files(
        store,
        &manifest,
        workspace.path(),
        &tree.build().expect("a tree"),
    );
    key
}

/// Seals a run beside `template` whose manifest names `comparable` in `comparable.inputs` and
/// `evaluation` in `evaluation_inputs`, as `(kind, digest)` pairs, and has no outputs.
pub(crate) fn seal_with_inputs(
    store: &Store,
    template: &RunKey,
    attempt: u32,
    comparable: &[(String, String)],
    evaluation: &[(String, String)],
) -> RunKey {
    let refs = |list: &[(String, String)]| -> serde_json::Value {
        let mut sorted = list.to_vec();
        sorted.sort();
        sorted
            .iter()
            .map(|(kind, digest)| serde_json::json!({"kind": kind, "digest": digest}))
            .collect()
    };
    let mut manifest = serde_json::to_value(store.read_manifest(template).expect("the manifest"))
        .expect("a manifest serialises");
    *manifest
        .pointer_mut("/run/attempt")
        .expect("the manifest names an attempt") = attempt.into();
    *manifest
        .pointer_mut("/comparable/inputs")
        .expect("the manifest has inputs") = refs(comparable);
    if !evaluation.is_empty() {
        manifest
            .as_object_mut()
            .expect("a manifest is an object")
            .insert("evaluation_inputs".into(), refs(evaluation));
    }
    // The key names the digest of the cell, which the new inputs change: read it from a probe.
    let probe: RunManifest = serde_json::from_value(manifest.clone()).expect("a manifest reads");
    *manifest
        .pointer_mut("/run/cell")
        .expect("the manifest names a cell") = probe.cell_digest().to_string().into();
    let manifest: RunManifest = serde_json::from_value(manifest).expect("a manifest reads");
    let key = manifest.run().clone();
    let mut writer = RunWriter::create(store, &manifest, Existing::Refuse).expect("a run starts");
    writer
        .tree(&RunTree::builder().build().expect("a tree"))
        .expect("the tree writes");
    writer.done().expect("the run seals");
    key
}
