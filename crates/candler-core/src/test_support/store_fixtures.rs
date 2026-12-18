//! Runs stored through the producers that store them: the steps of [`RunWriter`], written in the
//! order a consumer writes a run.

use candler_schemas::execution::{RunManifest, RunTree};
use candler_schemas::primitives::{NameVersion, RunKey};
use candler_schemas::trace::{TraceFile, TraceHeader};

use super::manifest::RunSpec;
use candler_core::store::Store;
use candler_core::store::run::{Existing, RunWriter};

/// A trace of no session: the header alone.
fn empty_trace() -> TraceFile {
    let reader: NameVersion = "claude-code-reader@0.1.0".parse().expect("a reader");
    TraceFile::new(TraceHeader::new(reader, Vec::new()), Vec::new(), Vec::new())
        .expect("a trace file")
}

/// Seals the run of `manifest` in `store` with no output file, as the runner does: the manifest,
/// an empty tree, an empty trace and `run.done` are written.
///
/// # Panics
///
/// Panics when the run already exists or a step of the seal fails.
pub fn seal(store: &Store, manifest: &RunManifest) {
    let tree = RunTree::builder().build().expect("an empty tree");
    let mut writer = RunWriter::create(store, manifest, Existing::Refuse)
        .unwrap_or_else(|e| panic!("run {} starts: {e}", manifest.run()));
    let run = manifest.run();
    writer
        .manifest(manifest)
        .unwrap_or_else(|e| panic!("run {run} seals: {e}"));
    writer
        .tree(&tree)
        .unwrap_or_else(|e| panic!("run {run} seals: {e}"));
    writer
        .trace(&empty_trace())
        .unwrap_or_else(|e| panic!("run {run} seals: {e}"));
    writer
        .done()
        .unwrap_or_else(|e| panic!("run {run} seals: {e}"));
}

/// Seals the run of `run` into `store`, holding no output, and returns its key.
///
/// # Panics
///
/// As [`seal`], and when the spec is not a valid manifest.
pub fn sealed(store: &Store, run: &RunSpec) -> RunKey {
    let manifest = run.manifest();
    seal(store, &manifest);
    manifest.run().clone() // BORROW: the caller owns the key
}

/// Starts the run of `run` in `store` and stops the seal after its manifest, which is how a run
/// is left by a supervisor killed mid-run: a manifest, no tree, no trace and no `run.done`.
/// Returns its key.
///
/// # Panics
///
/// As [`sealed`].
pub fn unsealed(store: &Store, run: &RunSpec) -> RunKey {
    let manifest = run.manifest();
    let mut writer = RunWriter::create(store, &manifest, Existing::Refuse)
        .unwrap_or_else(|e| panic!("run {} starts: {e}", manifest.run()));
    writer
        .manifest(&manifest)
        .unwrap_or_else(|e| panic!("run {} stops after its manifest: {e}", manifest.run()));
    manifest.run().clone() // BORROW: the caller owns the key
}
