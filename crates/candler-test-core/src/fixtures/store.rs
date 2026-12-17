//! Runs stored through the producers that store them: [`RunWriter`] and [`seal_run`].

use std::ops::ControlFlow;
use std::path::Path;

use candler_schemas::execution::{RunManifest, RunTree};
use candler_schemas::primitives::{NameVersion, RunKey};
use candler_schemas::trace::{TraceFile, TraceHeader};

use crate::fixtures::manifest::RunSpec;
use candler_core::runner::exec::seal::{SealStep, seal_run, seal_run_observed};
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
    // An empty tree names no file, so the workspace is never read.
    seal_files(store, manifest, Path::new("/"), &tree);
}

/// Seals the run of `manifest` in `store` as the runner does: each output file of `tree` is read
/// below `workspace` and stored as a blob, then the manifest, the tree, an empty trace and
/// `run.done` are written.
///
/// # Panics
///
/// Panics when the run already exists or a step of the seal fails.
pub fn seal_files(store: &Store, manifest: &RunManifest, workspace: &Path, tree: &RunTree) {
    let writer = RunWriter::create(store, manifest, Existing::Refuse)
        .unwrap_or_else(|e| panic!("run {} starts: {e}", manifest.run()));
    seal_run(writer, workspace, manifest, tree, &[], &empty_trace())
        .unwrap_or_else(|e| panic!("run {} seals: {e}", manifest.run()));
}

/// Seals the run of `run` into `store`, holding no output, and returns its key.
///
/// # Panics
///
/// As [`seal`], and when the spec is not a valid manifest.
#[expect(
    clippy::must_use_candidate,
    reason = "the run is written to the store; a guard often needs no key"
)]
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
#[expect(
    clippy::must_use_candidate,
    reason = "the run is written to the store; a guard often needs no key"
)]
pub fn unsealed(store: &Store, run: &RunSpec) -> RunKey {
    let manifest = run.manifest();
    let tree = RunTree::builder().build().expect("an empty tree");
    let writer = RunWriter::create(store, &manifest, Existing::Refuse)
        .unwrap_or_else(|e| panic!("run {} starts: {e}", manifest.run()));
    seal_run_observed(
        writer,
        Path::new("/"),
        &manifest,
        &tree,
        &[],
        &empty_trace(),
        |step| {
            if step == SealStep::Manifest {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        },
    )
    .unwrap_or_else(|e| panic!("run {} stops after its manifest: {e}", manifest.run()));
    manifest.run().clone() // BORROW: the caller owns the key
}
