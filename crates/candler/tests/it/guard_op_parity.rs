//! Guards for the parity of the command line and the library: on one store, the JSON a verb
//! prints is the record its operation returns. One test per verb.
#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

use candler_core::jobs::dir::JobDir;
use candler_core::ops::context::Context;
use candler_core::ops::inspect::{Inspected, inspect};
use candler_core::store::Store;
use candler_schemas::execution::JobRecord;
use candler_schemas::primitives::JobId;
use candler_test_core::fixtures::ids::digest_text;
use candler_test_core::fixtures::manifest::{CellSpec, RunSpec};
use candler_test_core::fixtures::store::seal;
use serde::Serialize;
use serde_json::{Value, json};

use crate::drivers;

/// The context of a library caller that names `store` and works in `home`.
fn context(home: &Path, store: &Path) -> Context {
    let mut context = Context::new(
        home.to_path_buf(),
        drivers::builtin().clone(),
        env!("CARGO_BIN_EXE_candler").into(),
    );
    context.store = Some(store.to_path_buf());
    context
}

/// Asserts that `candler --store <store> <args>`, run from `home`, prints `record`.
fn assert_prints<T: Serialize>(home: &Path, store: &Path, args: &[&str], record: &T) {
    let out = Command::new(env!("CARGO_BIN_EXE_candler"))
        .current_dir(home)
        .env_remove("CANDLER_STORE")
        .arg("--store")
        .arg(store)
        .args(args)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let printed: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    let returned = serde_json::to_value(record).expect("the record serialises");
    assert_eq!(printed, returned, "{args:?}");
}

/// Guards: what `candler inspect` prints for a run and for a job is the record the `inspect`
/// operation returns to a library caller.
/// Oracle: the operation's record, serialised.
/// Bite: a verb that changes, adds or drops a field before it prints, or reads another store.
#[tokio::test]
async fn inspect_prints_the_record_of_the_operation() {
    let temp = tempfile::tempdir().expect("a temp dir");
    let home = temp.path();
    let root = home.join("store");
    let store = Store::init(&root).expect("a store");
    let job: JobId = "018f2b3c-4d5e-7a6b-8c7d-000000000001"
        .parse()
        .expect("a job id");
    let manifest = RunSpec {
        job: Some(job.clone()), // BORROW: the manifest names the job
        ..RunSpec::new(CellSpec::of(&[("plan.a", json!(1))]))
    }
    .manifest();
    let run = manifest.run().to_string();
    seal(&store, &manifest);
    let record: JobRecord = serde_json::from_value(json!({
        "schema": "job-record/1",
        "id": job.to_string(),
        "supervisor": {"pid": 4242, "start": {"kind": "unavailable"}},
        "spec_digest": digest_text('b'),
        "state": "running",
    }))
    .expect("a job record");
    let dir = JobDir::create(store.layout(), job.clone(), &record).expect("the job directory");
    fs::write(dir.path().join("events.jsonl"), "").expect("the log");

    let context = context(home, &root);
    for target in [run, job.to_string()] {
        let found = inspect(&context, &target).await.expect("the operation");
        let args = ["inspect", target.as_str()];
        match found {
            Inspected::Run(record) => assert_prints(home, &root, &args, &record),
            Inspected::Job(record) => assert_prints(home, &root, &args, &record),
        }
    }
}
