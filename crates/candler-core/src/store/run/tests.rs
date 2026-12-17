//! Guards for the recovery steps of the run store: sealing a run that stopped and numbering the
//! next attempt. Both are steps the job and the runner take; no consumer calls them.

use std::fs;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::{Existing, RunWriter};
use crate::store::Store;
use crate::test_support::run_spec::{CellSpec, RunSpec};
use candler_schemas::execution::RunManifest;

/// A manifest of the cell whose one value is `value`, as replicate `replicate` and attempt
/// `attempt`; the run key carries the cell's real digest.
fn manifest_of(value: i64, replicate: u32, attempt: u32) -> RunManifest {
    RunSpec {
        replicate,
        attempt,
        ..RunSpec::new(CellSpec::of(&[("plan.a", json!(value))]))
    }
    .manifest()
}

/// Guards: Cond 6 — `seal_interrupted` seals a run that stopped before `run.done` as
/// `invalid {interrupted}`, a second seal is refused, and the next attempt number of its cell and
/// replicate is one higher while another replicate and another cell are not counted.
/// Oracle: the `manifest.json` a `serde_json` read of the run directory gives, and the attempt
/// numbers written by hand from R01 §Run store.
/// Bite: `seal_interrupted` writing another reason, or `next_attempt` returning the highest
/// attempt instead of one past it, fails.
#[test]
fn an_unsealed_run_is_sealed_interrupted_and_the_next_attempt_is_one_higher() {
    let scratch = TempDir::new().expect("a store directory");
    let store = Store::init(scratch.path()).expect("init");
    let run = manifest_of(1, 1, 1);
    let key = run.run().clone();
    let run_dir = scratch.path().join("runs").join(key.to_string());
    drop(RunWriter::create(&store, &run, Existing::Refuse).expect("a run starts"));
    assert_eq!(store.next_attempt(key.cell(), 1).expect("next"), 2);

    let sealed = store.seal_interrupted(&key).expect("seal the run");
    assert_eq!(sealed.run(), &key);
    let stored: Value =
        serde_json::from_slice(&fs::read(run_dir.join("manifest.json")).expect("read"))
            .expect("a manifest");
    assert_eq!(
        stored["integrity"],
        json!({"kind": "invalid", "reason": "interrupted"})
    );
    assert!(run_dir.join("run.done").is_file());
    assert_eq!(store.next_attempt(key.cell(), 1).expect("next"), 2);
    assert!(
        store.seal_interrupted(&key).is_err(),
        "a sealed run is not sealed twice"
    );
    // Another replicate and another cell do not count.
    assert_eq!(store.next_attempt(key.cell(), 2).expect("next"), 1);
    let other = manifest_of(2, 1, 1);
    assert_eq!(store.next_attempt(other.run().cell(), 1).expect("next"), 1);
}

/// Guards: Cond 6 — a finished run is refused a seal, and its next attempt is 2.
/// Oracle: the attempt number written by hand.
/// Bite: `seal_interrupted` accepting a run that holds `run.done` fails.
#[test]
fn a_finished_run_is_refused_a_seal() {
    let scratch = TempDir::new().expect("a store directory");
    let store = Store::init(scratch.path()).expect("init");
    let run = manifest_of(1, 1, 1);
    let key = run.run().clone();
    RunWriter::create(&store, &run, Existing::Refuse)
        .expect("a run starts")
        .done()
        .expect("seal the run");
    assert!(store.seal_interrupted(&key).is_err());
    assert_eq!(store.next_attempt(key.cell(), 1).expect("next"), 2);
}
