//! Guards for what the real runner seals of the files an agent leaves: under `candler run` the
//! agent leaves a file set in its workspace, and the run the store keeps holds those files as
//! blobs, with the execute bit the agent gave them. What the evaluation context does with such a
//! run (the file rule, the digest and the private copies) is guarded in `evaluation/context/tests.rs`
//! of the core. The runner never collects `.claude` (`EXCLUDED_DIRS` in the Claude Code driver's
//! `discovery.rs`).
#![cfg(test)]
#![cfg(unix)]

use crate::support::cli_run::{World, world};
use crate::support::seam::finish;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt as _;

use candler_core::store::Store;
use candler_schemas::execution::TreeEntry;
use candler_schemas::primitives::RunKey;

/// Runs the experiment of a world whose agent leaves `files` (each `(path, bytes, executable)`)
/// through `candler run`, and returns the world, its store and the one sealed run.
fn sealed_run_with(files: &[(&str, &[u8])], executable: &[&str]) -> (World, Store, RunKey) {
    let world = world();
    world.agent_leaves(files);
    for path in executable {
        world.agent_leaves_executable(path);
    }
    let launched = world.launch();
    finish(&world, &launched);
    world.assert_sealed(1);
    let store = Store::open(&world.store()).expect("the store opens");
    let run = store
        .runs()
        .expect("the runs list")
        .into_iter()
        .next()
        .expect("a run")
        .key;
    (world, store, run)
}

/// The files of the tree `run` sealed: path to (bytes of the blob, execute bit, mode and link
/// count of the blob).
fn stored_files(store: &Store, run: &RunKey) -> BTreeMap<String, (Vec<u8>, bool, u32, u64)> {
    let mut found = BTreeMap::new();
    for entry in store.read_tree(run).expect("the tree reads").entries() {
        if let TreeEntry::File {
            path,
            sha256,
            executable,
            ..
        } = entry
        {
            let blob = store.blob_path(sha256);
            let meta = fs::metadata(&blob).expect("a blob");
            found.insert(
                path.to_string(),
                (
                    fs::read(&blob).expect("a blob reads"),
                    *executable,
                    meta.mode() & 0o777,
                    meta.nlink(),
                ),
            );
        }
    }
    found
}

/// Guards: R9 and I11 — a run made by `candler run` over an agent that leaves nested files stores
/// each one as a blob of its own bytes, read-only with one link, under its run-relative path, and
/// stores nothing else. Oracle: the paths and bytes the fake agent is told to leave, written here
/// by hand, and `stat` of the blobs.
/// Bite: leave a file out of the tree, or store a blob writable or hard-linked to the workspace.
#[test]
fn the_runner_seals_the_files_the_agent_left_as_read_only_blobs() {
    let leaves: [(&str, &[u8]); 3] = [
        ("a.py", b"a.py"),
        ("sub/deep/b.py", b"sub/deep/b.py"),
        ("sub/c.json", b"sub/c.json"),
    ];
    let (_world, store, run) = sealed_run_with(&leaves, &[]);
    let stored = stored_files(&store, &run);
    let expected: BTreeMap<String, (Vec<u8>, bool, u32, u64)> = leaves
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), (bytes.to_vec(), false, 0o444, 1)))
        .collect();
    assert_eq!(stored, expected);
}

/// Guards: R9 and I11 — an output the agent left with an execute bit is stored with the bit, and
/// one without is stored without: the run keeps the bit it collected, which the context later
/// materialises as `0555` or `0444`. The run is made by `candler run` over a fake agent whose
/// `run.sh` is executable. Oracle: the mode given to the file the agent leaves.
/// Bite: drop the execute bit when the tree entry is made.
#[test]
fn the_runner_keeps_the_execute_bit_of_an_output() {
    let leaves: [(&str, &[u8]); 2] = [("run.sh", b"#!/bin/sh\n"), ("note.txt", b"note\n")];
    let (_world, store, run) = sealed_run_with(&leaves, &["run.sh"]);
    let stored = stored_files(&store, &run);
    let bit = |name: &str| stored.get(name).map(|(_, executable, ..)| *executable);
    assert_eq!(bit("run.sh"), Some(true), "the execute bit of the script");
    assert_eq!(bit("note.txt"), Some(false), "the plain file has none");
}
