//! The one producer of a sealed run that holds output files, for guards that read what a run
//! stored. It seals through the runner's own `seal_run`, the step that stores each output's blob,
//! so a gap in that step shows in every guard that reads outputs.

use std::fs;
use std::str::FromStr as _;

use candler_core::store::Store;
use candler_schemas::execution::{RunManifest, RunTree, TreeEntry};
use candler_schemas::primitives::{Digest, RelPath, RunKey};
use candler_test_core::fixtures::store::seal_files;

/// One file the agent left in its workspace.
pub struct File {
    pub path: &'static str,
    pub bytes: &'static [u8],
}

/// Seals a new run beside `template`, whose manifest it copies with `attempt`, over a workspace
/// that holds exactly `files`, and returns its key. The runner's `seal_run` stores each file as a
/// blob, then writes the manifest, the tree and `run.done`.
pub fn seal_workspace(store: &Store, template: &RunKey, attempt: u32, files: &[File]) -> RunKey {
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
