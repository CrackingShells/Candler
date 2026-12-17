//! Guards for the run context a plug-in receives: the digest of what was materialised, the file
//! rule that chooses the artifacts, and the isolation of the workspace from the store. The digest
//! vectors come from the independent Python generator `gen_live_context.py`; the path sets are
//! written out by hand below.

use crate::test_support::legacy::import::{cell_of, copy_tree, import_with_reader, mini};
use crate::test_support::mini_store::{mini_copy, mini_into};
use crate::test_support::sealed_run::{File, seal_with_inputs, seal_workspace};
use candler_test_std::oracle::file_set;

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::str::FromStr as _;

use super::{ContextError, assemble, materialise, union_needs};
use crate::store::Store;
use candler_schemas::evaluation::{ContextArtifact, Needs, RunContext};
use candler_schemas::execution::TreeEntry;
use candler_schemas::primitives::{Digest, FieldPath, RelPath, RunKey};
use candler_schemas::refusal::Refusal as _;
use sha2::{Digest as _, Sha256};

/// The metadata path every suite entry of the parity suite needs.
const DOMAIN: &str = "plan.prompt_domain_name";

/// The needs of the parity suite: every output, and the domain name.
fn parity_needs() -> Needs {
    let mut needs = Needs::default();
    needs.artifacts = vec!["outputs/**".into()];
    needs.metadata = vec![FieldPath::from_str(DOMAIN).expect("a field path")];
    needs
}

/// Needs with the given artifact globs and no metadata.
fn needs_of(globs: &[&str]) -> Needs {
    let mut needs = Needs::default();
    needs.artifacts = globs.iter().map(|g| (*g).to_owned()).collect();
    needs
}

/// A store that holds the import of the mini-corpus, and the directory that keeps it alive.
fn mini_store(corpus: &Path) -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let store = Store::init(dir.path()).expect("the store initialises");
    import_with_reader(corpus, &store).expect("the corpus imports");
    (dir, store)
}

/// The sealed run of `replicate` in the store.
fn key_of(store: &Store, replicate: u32) -> RunKey {
    store
        .runs()
        .expect("the runs list")
        .into_iter()
        .find(|entry| entry.key.replicate() == replicate)
        .unwrap_or_else(|| panic!("no run {replicate} in the store"))
        .key
}

/// The lowercase hex of the SHA-256 of `bytes`, taken here and not from the store.
fn sha256_of(bytes: &[u8]) -> Digest {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        hex.extend(char::from_digit(u32::from(byte >> 4), 16));
        hex.extend(char::from_digit(u32::from(byte & 0xf), 16));
    }
    Digest::from_hex(&hex).expect("a digest")
}

/// The vector table, as `toml::Table`.
fn live_vectors() -> toml::Table {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/vectors/live_context_runs.toml"),
    )
    .expect("the vectors read");
    text.parse().expect("the vectors parse")
}

/// A text field of a vector.
fn text_at<'t>(vector: &'t toml::Value, key: &str) -> &'t str {
    vector
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("the vector lacks `{key}`"))
}

/// The replicate `N` of a vector's `<config>/run-<N>`.
fn replicate_of(run: &str) -> u32 {
    run.rsplit_once("run-")
        .and_then(|(_, number)| number.parse().ok())
        .unwrap_or_else(|| panic!("`{run}` is not `<config>/run-<N>`"))
}

/// The digest of the context that `run` of `store` gets in a fresh workspace.
fn context_of(store: &Store, run: &RunKey, needs: &Needs, workspace: &Path) -> RunContext {
    let assembled = assemble(store, run, needs).expect("the run assembles");
    materialise(&assembled, workspace).expect("the run materialises")
}

/// The needs of a request that serves one kind per entry of `parts` (`trace`, `raw` or
/// `manifest`, each declared by a kind of its own) and a kind that wants the parity suite's
/// artifacts and metadata, folded the way the engine folds the kinds of a plug-in.
fn needs_declaring(parts: &[&str]) -> Needs {
    let mut kinds = vec![parity_needs()];
    for part in parts {
        let mut kind = Needs::default();
        match *part {
            "trace" => kind.trace = true,
            "raw" => kind.raw = true,
            "manifest" => kind.manifest = true,
            other => panic!("`{other}` is not a part of a run"),
        }
        kinds.push(kind);
    }
    union_needs(&kinds)
}

/// The files the store holds for the trace, the raw streams and the manifest of `run`, each as
/// its path in the store and its path below a workspace. The streams are listed from the store's
/// `raw/` directory.
fn stored_parts(store: &Store, run: &RunKey) -> Vec<(PathBuf, String)> {
    let layout = store.layout();
    let mut parts = vec![(layout.trace(run), "trace.jsonl".to_owned())];
    let mut streams: Vec<String> = fs::read_dir(layout.raw_dir(run))
        .expect("the raw directory lists")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a UTF-8 name")
        })
        .collect();
    streams.sort();
    for name in streams {
        parts.push((layout.raw_dir(run).join(&name), format!("raw/{name}")));
    }
    parts.push((layout.manifest(run), "manifest.json".to_owned()));
    parts
}

/// Guards: R9 and R01 §Evaluator protocol — kinds that declare `trace`, `raw` and `manifest`, folded as the engine folds them, get `context.trace`, `context.raw[]` and `context.manifest`: each a private read-only copy (`0444`, one link, an inode of its own) of the file the store holds, whose bytes hash to the sha256 the context states; and a request that declares none of them is served none. Oracle: the sha256, bytes and inode of the store's own `trace.jsonl`, `raw/<stream>.jsonl.gz` and `manifest.json`, read here.
#[test]
fn kinds_that_declare_the_run_parts_are_served_their_stored_bytes() {
    let (_keep, store) = mini_copy();
    let run = key_of(&store, 6);
    let stored = stored_parts(&store, &run);
    assert!(
        stored.len() >= 3,
        "the run stores a trace, a stream and a manifest"
    );

    let workspace = tempfile::tempdir().expect("a workspace");
    let context = context_of(
        &store,
        &run,
        &needs_declaring(&["trace", "raw", "manifest"]),
        workspace.path(),
    );
    let trace = context.trace().expect("the context serves the trace");
    let manifest = context.manifest().expect("the context serves the manifest");
    let mut served: Vec<(String, String, Digest)> = vec![
        (
            "trace.jsonl".to_owned(),
            trace.abs.clone(),
            trace.sha256.clone(),
        ),
        (
            "manifest.json".to_owned(),
            manifest.abs.clone(),
            manifest.sha256.clone(),
        ),
    ];
    assert_eq!(trace.path.as_str(), "trace.jsonl");
    assert_eq!(manifest.path.as_str(), "manifest.json");
    for raw in context.raw() {
        let name = format!("raw/{}.jsonl.gz", raw.stream);
        served.push((name, raw.path.clone(), raw.sha256.clone()));
    }
    assert_eq!(
        served.len(),
        stored.len(),
        "one served file per stored part"
    );

    for (in_store, below) in &stored {
        let (_, abs, stated) = served
            .iter()
            .find(|(name, _, _)| name == below)
            .unwrap_or_else(|| panic!("`{below}` is not served"));
        let copy = Path::new(abs);
        assert_eq!(
            copy,
            workspace.path().join(below),
            "where {below} is served"
        );
        let bytes = fs::read(in_store).expect("a stored file reads");
        assert_eq!(
            fs::read(copy).expect("a copy reads"),
            bytes,
            "bytes of {below}"
        );
        assert_eq!(&sha256_of(&bytes), stated, "the digest stated for {below}");
        let (meta, original) = (
            fs::metadata(copy).expect("a copy"),
            fs::metadata(in_store).expect("a stored file"),
        );
        assert_eq!(meta.mode() & 0o777, 0o444, "the mode of {below}");
        assert_eq!(meta.nlink(), 1, "{below} has one link");
        assert_ne!(
            meta.ino(),
            original.ino(),
            "{below} is not the store's inode"
        );
    }

    let bare = tempfile::tempdir().expect("a workspace");
    let plain = context_of(&store, &run, &parity_needs(), bare.path());
    assert!(
        plain.trace().is_none() && plain.manifest().is_none() && plain.raw().is_empty(),
        "a request that declares no part is served none"
    );
    assert!(
        !bare.path().join("trace.jsonl").exists() && !bare.path().join("raw").exists(),
        "no part is copied for a request that declares none"
    );
}

/// Guards: R9 — the digest of a materialised live context equals the independent vector of the run's raw `outputs/` files and `experiment.json`, and a twin whose `domain.py` differs by one byte has the vector of the twin, which is not the original's, and a context that also serves the trace, the raw streams or the manifest has the vector of its `[[served]]` row, whose recorded hashes equal the hashes of the files the store holds. Oracle: `live_context_runs.toml`, written by `gen_live_context.py` with python `rfc8785` from the raw corpus and the stored files' hashes.
#[test]
fn the_live_context_digest_is_the_independent_vector() {
    let vectors = live_vectors();
    let runs = vectors
        .get("run")
        .and_then(toml::Value::as_array)
        .expect("the vectors list runs");
    assert_eq!(runs.len(), 3, "vector runs");
    let twin = vectors.get("twin").expect("the vectors hold a twin");

    let (_keep, store) = mini_copy();
    let mut base_digest = None;
    for vector in runs {
        let (cell, run, digest) = (
            text_at(vector, "cell"),
            text_at(vector, "run"),
            text_at(vector, "digest"),
        );
        let replicate = replicate_of(run);
        assert_eq!(cell_of(replicate), cell, "the cell of {run}");
        let workspace = tempfile::tempdir().expect("a workspace");
        let context = context_of(
            &store,
            &key_of(&store, replicate),
            &parity_needs(),
            workspace.path(),
        );
        assert!(!context.artifacts().is_empty(), "{run} has artifacts");
        assert_eq!(context.context_digest().to_string(), digest, "{run}");
        if run == text_at(twin, "run") {
            base_digest = Some(digest.to_owned());
        }
    }

    // The twin: the same corpus with one byte of one output of run 6 changed.
    let copy = tempfile::tempdir().expect("a corpus copy");
    copy_tree(&mini(), copy.path());
    let target = copy
        .path()
        .join(text_at(twin, "cell"))
        .join("_run_cache/with_skill/run-6/outputs")
        .join(text_at(twin, "file"));
    let mut bytes = fs::read(&target).expect("the output reads");
    assert_eq!(
        twin.get("xor_first_byte").and_then(toml::Value::as_integer),
        Some(1)
    );
    let first = bytes.first_mut().expect("a non-empty output");
    *first ^= 1;
    fs::write(&target, &bytes).expect("the twin output writes");
    let (_keep_twin, twin_store) = mini_store(copy.path());
    let workspace = tempfile::tempdir().expect("a workspace");
    let twin_context = context_of(
        &twin_store,
        &key_of(&twin_store, replicate_of(text_at(twin, "run"))),
        &parity_needs(),
        workspace.path(),
    );
    let twin_digest = twin_context.context_digest().to_string();
    assert_eq!(twin_digest, text_at(twin, "digest"), "the twin");
    assert_ne!(
        Some(twin_digest),
        base_digest,
        "one byte changes the digest"
    );

    let vectors = toml::Value::Table(vectors);
    let served = tables_at(&vectors, "served");
    let mut declared: Vec<&str> = Vec::new();
    for vector in served {
        declared.extend(tables_at_str(vector, "needs"));
    }
    for part in ["trace", "raw", "manifest"] {
        assert!(
            declared.contains(&part),
            "the vector rows serve the {part} in some row"
        );
    }
    for vector in served {
        let run = text_at(vector, "run");
        let parts: Vec<&str> = tables_at_str(vector, "needs");
        let key = key_of(&store, replicate_of(run));
        let stored = |name: &str| {
            sha256_of(
                &fs::read(store.layout().run_dir(&key).join(name)).expect("a stored file reads"),
            )
        };
        // The hashes the row records are those of the files this store holds.
        if parts.contains(&"trace") {
            assert_eq!(
                stored("trace.jsonl").to_string(),
                text_at(vector, "trace_sha256"),
                "trace of {run}"
            );
        }
        if parts.contains(&"manifest") {
            assert_eq!(
                stored("manifest.json").to_string(),
                text_at(vector, "manifest_sha256"),
                "manifest of {run}"
            );
        }
        if parts.contains(&"raw") {
            for stream in tables_at(vector, "raw") {
                let name = format!("raw/{}.jsonl.gz", text_at(stream, "stream"));
                assert_eq!(
                    stored(&name).to_string(),
                    text_at(stream, "sha256"),
                    "{name} of {run}"
                );
            }
        }
        let workspace = tempfile::tempdir().expect("a workspace");
        let context = context_of(&store, &key, &needs_declaring(&parts), workspace.path());
        assert_eq!(
            context.context_digest().to_string(),
            text_at(vector, "digest"),
            "{run} serving {parts:?}"
        );
    }
}

/// Guards: R9 and I11 — a plug-in that appends to, or overwrites, a materialised file (an artifact, the trace, a raw stream or the manifest), after making it writable as a careless one would, leaves every blob, the trace, the raw streams and the manifest of the store with their bytes and modes. Oracle: the sha256 the store's tree records for each blob, and a read of each stored file's bytes and mode taken here before the plug-in writes.
#[test]
fn a_plug_in_cannot_write_through_to_the_store() {
    let (_keep, store) = mini_copy();
    let run = key_of(&store, 6);
    let workspace = tempfile::tempdir().expect("a workspace");
    let context = context_of(
        &store,
        &run,
        &needs_declaring(&["trace", "raw", "manifest"]),
        workspace.path(),
    );
    assert!(context.artifacts().len() >= 3, "the run has artifacts");

    let tree = store.read_tree(&run).expect("the tree reads");
    let mut recorded: Vec<(PathBuf, RelPath, Digest)> = Vec::new();
    for entry in tree.entries() {
        if let TreeEntry::File { path, sha256, .. } = entry {
            recorded.push((store.blob_path(sha256), path.clone(), sha256.clone()));
        }
    }
    let before: Vec<(Vec<u8>, u32)> = recorded
        .iter()
        .map(|(blob, _, _)| {
            let meta = fs::metadata(blob).expect("a blob");
            (fs::read(blob).expect("a blob reads"), meta.mode())
        })
        .collect();

    let parts = stored_parts(&store, &run);
    let parts_before: Vec<(Vec<u8>, u32)> = parts
        .iter()
        .map(|(file, _)| {
            (
                fs::read(file).expect("a stored file reads"),
                fs::metadata(file).expect("a stored file").mode(),
            )
        })
        .collect();
    for (_, below) in &parts {
        let copy = workspace.path().join(below);
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o644)).expect("chmod u+w");
        let mut append = OpenOptions::new().append(true).open(&copy).expect("opens");
        append.write_all(b"\nTAMPERED\n").expect("appends");
        drop(append);
        let mut head = OpenOptions::new().write(true).open(&copy).expect("opens");
        head.write_all(b"XXXX").expect("overwrites");
    }

    for (blob, path, sha) in &recorded {
        let copy = workspace.path().join("outputs").join(path.as_str());
        assert_eq!(
            fs::read(&copy).expect("a copy reads"),
            fs::read(blob).expect("a blob reads"),
            "the copy of {path} holds the blob's bytes"
        );
        assert_eq!(&sha256_of(&fs::read(blob).expect("a blob reads")), sha);
        // A careless plug-in makes the file writable, appends, then overwrites the head.
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o644)).expect("chmod u+w");
        let mut append = OpenOptions::new().append(true).open(&copy).expect("opens");
        append.write_all(b"\nTAMPERED\n").expect("appends");
        drop(append);
        let mut head = OpenOptions::new().write(true).open(&copy).expect("opens");
        head.write_all(b"XXXX").expect("overwrites");
    }

    for ((blob, path, sha), (bytes, mode)) in recorded.iter().zip(&before) {
        let after = fs::read(blob).expect("a blob reads");
        assert_eq!(&sha256_of(&after), sha, "the store blob of {path}");
        assert_eq!(&after, bytes, "the bytes of the store blob of {path}");
        assert_eq!(
            fs::metadata(blob).expect("a blob").mode(),
            *mode,
            "the mode of the store blob of {path}"
        );
    }
    for ((file, below), (bytes, mode)) in parts.iter().zip(&parts_before) {
        assert_eq!(
            &fs::read(file).expect("a stored file reads"),
            bytes,
            "the stored bytes of {below}"
        );
        assert_eq!(
            fs::metadata(file).expect("a stored file").mode(),
            *mode,
            "the stored mode of {below}"
        );
    }
}

/// Guards: R9 — the digest of a materialised context is taken from the bytes written to the workspace, and a store blob that no longer holds the bytes of its recorded sha256, or a stored trace that changed between `assemble` and `materialise`, is refused with `CorruptBlob` naming the stored file, and no context. Oracle: a blob of the store, and the stored trace of another store, each overwritten here with other bytes, so the recorded sha256 and the written bytes differ.
#[test]
fn a_corrupt_blob_is_refused_and_not_digested() {
    let (_keep, store) = mini_copy();
    let run = key_of(&store, 6);
    let tree = store.read_tree(&run).expect("the tree reads");
    let victim = tree
        .entries()
        .iter()
        .find_map(|entry| {
            if let TreeEntry::File { path, sha256, .. } = entry {
                Some((path.clone(), sha256.clone()))
            } else {
                None
            }
        })
        .expect("the run stores a file");
    let blob = store.blob_path(&victim.1);
    fs::set_permissions(&blob, fs::Permissions::from_mode(0o644)).expect("chmod u+w");
    fs::write(&blob, b"not the recorded bytes").expect("the blob is overwritten");

    let workspace = tempfile::tempdir().expect("a workspace");
    let assembled = assemble(&store, &run, &parity_needs()).expect("the run assembles");
    let outcome = materialise(&assembled, workspace.path());
    assert!(
        matches!(&outcome, Err(ContextError::CorruptBlob { stored, .. }) if *stored == blob),
        "a corrupt blob must be refused, naming the blob, got {outcome:?}"
    );

    // A stored file with no blob: the hash taken at assembly is the record, and the file changes
    // after it.
    let (_keep, store) = mini_copy();
    let run = key_of(&store, 6);
    let workspace = tempfile::tempdir().expect("a workspace");
    let assembled =
        assemble(&store, &run, &needs_declaring(&["trace"])).expect("the run assembles");
    let trace = store.layout().trace(&run);
    fs::set_permissions(&trace, fs::Permissions::from_mode(0o644)).expect("chmod u+w");
    fs::write(&trace, b"not the assembled bytes").expect("the trace is overwritten");
    let outcome = materialise(&assembled, workspace.path());
    assert!(
        matches!(&outcome, Err(ContextError::CorruptBlob { stored, .. }) if *stored == trace),
        "a trace changed after assembly must be refused, naming the trace, got {outcome:?}"
    );
}

/// Guards: R9 — the file rule drops `.claude/` at any depth unless a glob names it: `outputs/**`
/// keeps `domain.py` only, and `outputs/.claude/**` keeps `.claude/x.py` and not `.claude/.hid`.
/// The runner never collects `.claude` (`EXCLUDED_DIRS`, `discovery.rs` of the Claude Code driver), so
/// these runs are sealed through the runner's `seal_run` over a workspace made here. Oracle: hand-listed
/// path sets from R03's file rule.
#[test]
fn the_file_rule_treats_a_stored_dot_claude_by_its_glob() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 12);
    let plain = |path: &'static str| File {
        path,
        bytes: path.as_bytes(),
    };
    let cases: [(&str, Vec<File>, &str, &[&str]); 2] = [
        (
            "dropped at any depth",
            vec![
                plain("domain.py"),
                plain(".claude/x.py"),
                plain(".claude/deep/y.py"),
                plain("sub/.claude/z.py"),
            ],
            "outputs/**",
            &["domain.py"],
        ),
        (
            "kept when a glob names it",
            vec![
                plain("domain.py"),
                plain(".claude/x.py"),
                plain(".claude/.hid"),
            ],
            "outputs/.claude/**",
            &[".claude/x.py"],
        ),
    ];
    for (n, (name, stored, glob, kept)) in (2_u32..).zip(cases) {
        let run = seal_workspace(&store, &template, n, &stored);
        let workspace = tempfile::tempdir().expect("a workspace");
        context_of(&store, &run, &needs_of(&[glob]), workspace.path());
        let expected: BTreeSet<String> = kept.iter().map(|p| (*p).to_owned()).collect();
        assert_eq!(
            file_set(&workspace.path().join("outputs")),
            expected,
            "materialised files: {name}"
        );
    }
}

/// Guards: R9 and I11 — a file of an imported folder that has an execute bit materialises as `0555`
/// and one that has none as `0444`, each a private copy with one link. Oracle: `stat` of the
/// copies, and the mode given here to a copy of the corpus before it is imported.
#[test]
fn an_imported_executable_materialises_as_a_private_0555_copy() {
    let copy = tempfile::tempdir().expect("a corpus copy");
    copy_tree(&mini(), copy.path());
    let outputs = copy
        .path()
        .join(cell_of(12))
        .join("_run_cache/with_skill/run-12/outputs");
    let (script, plain) = (outputs.join("run.sh"), outputs.join("note.txt"));
    fs::write(&script, b"#!/bin/sh\n").expect("a script writes");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("a mode");
    fs::write(&plain, b"note\n").expect("a note writes");
    fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).expect("a mode");
    let (_keep, store) = mini_store(copy.path());
    let workspace = tempfile::tempdir().expect("a workspace");
    context_of(
        &store,
        &key_of(&store, 12),
        &needs_of(&["outputs/**"]),
        workspace.path(),
    );

    let modes =
        |name: &str| fs::metadata(workspace.path().join("outputs").join(name)).expect("a copy");
    assert_eq!(
        modes("run.sh").mode() & 0o777,
        0o555,
        "the mode of the script"
    );
    assert_eq!(modes("run.sh").nlink(), 1, "the script has one link");
    assert_eq!(
        modes("note.txt").mode() & 0o777,
        0o444,
        "the mode of the note"
    );
    assert_eq!(modes("note.txt").nlink(), 1, "the note has one link");
}

/// Guards: I11 — a workspace that is, or lies above, the store root is refused before any directory is made, so a plug-in cannot reach the store through its own workspace. Oracle: the parent of the store root, and the store root itself, handed in as workspaces.
#[test]
fn a_workspace_that_contains_the_store_is_refused() {
    let holder = tempfile::tempdir().expect("a holder directory");
    let root = holder.path().join("store");
    fs::create_dir(&root).expect("a store directory");
    let store = mini_into(&root);
    let run = key_of(&store, 6);
    let assembled = assemble(&store, &run, &parity_needs()).expect("the run assembles");
    for workspace in [holder.path(), root.as_path()] {
        let outcome = materialise(&assembled, workspace);
        assert!(
            matches!(outcome, Err(ContextError::Workspace { .. })),
            "{} must be refused, got {outcome:?}",
            workspace.display()
        );
    }
    assert!(
        !holder.path().join("outputs").exists(),
        "no outputs/ was made above the store"
    );
}

/// The vectors of the context that serves inputs, as `toml::Table`.
fn input_vectors() -> toml::Table {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/vectors/context_inputs.toml"),
    )
    .expect("the vectors read");
    text.parse().expect("the vectors parse")
}

/// The strings of the array `key` of `value`.
fn tables_at_str<'t>(value: &'t toml::Value, key: &str) -> Vec<&'t str> {
    tables_at(value, key)
        .iter()
        .map(|item| item.as_str().expect("a string"))
        .collect()
}

/// The array of tables `key` of `value`.
fn tables_at<'t>(value: &'t toml::Value, key: &str) -> &'t [toml::Value] {
    value
        .get(key)
        .and_then(toml::Value::as_array)
        .unwrap_or_else(|| panic!("the vector lacks `{key}`"))
}

/// One input of a vector, as the fabricated store holds it: its kind, the manifest list that
/// names it, its digest, and its files by path and content.
struct HeldInput {
    kind: String,
    in_evaluation_inputs: bool,
    digest: Digest,
    files: Vec<(String, String)>,
}

/// Stores the files and the list blob of every input of `vector` as the campaign's input-blob
/// layout says, and returns what was stored. The list blob's bytes are the vector's `list_json`.
fn store_inputs(store: &Store, vector: &toml::Value) -> Vec<HeldInput> {
    let mut held = Vec::new();
    for input in tables_at(vector, "input") {
        let files: Vec<(String, String)> = tables_at(input, "file")
            .iter()
            .map(|f| {
                (
                    text_at(f, "path").to_owned(),
                    text_at(f, "content").to_owned(),
                )
            })
            .collect();
        for (_, content) in &files {
            store
                .put_blob(content.as_bytes(), None)
                .expect("a file blob stores");
        }
        let digest = store
            .put_blob(text_at(input, "list_json").as_bytes(), None)
            .expect("the list blob stores");
        assert_eq!(digest.to_string(), text_at(input, "digest"), "the list key");
        held.push(HeldInput {
            kind: text_at(input, "kind").to_owned(),
            in_evaluation_inputs: text_at(input, "list") == "evaluation",
            digest,
            files,
        });
    }
    held
}


/// Needs that name only the input `kinds`.
fn input_needs(kinds: &[&str]) -> Needs {
    let mut needs = Needs::default();
    needs.inputs = kinds
        .iter()
        .map(|k| k.parse().expect("a plain name"))
        .collect();
    needs
}

/// The `(kind, digest)` pairs of the held inputs that live in the chosen manifest list.
fn pairs(held: &[HeldInput], evaluation: bool) -> Vec<(String, String)> {
    held.iter()
        .filter(|h| h.in_evaluation_inputs == evaluation)
        .map(|h| (h.kind.clone(), h.digest.to_string()))
        .collect()
}

/// Guards: R01 §Evaluator protocol and I8 — a need for the kinds `servers` (in `comparable.inputs`) and `truth` (in `evaluation_inputs`) gives one `{kind, path, digest}` per kind; each `path` is a tree whose files carry the bytes of their blobs and cannot be written; the input digests are the keys of the list blobs; and the request's `context_digest` is the independent value that covers `{kind, digest}` of exactly the inputs served, with `build_inputs` and the unserved kinds left out. Oracle: `context_inputs.toml`, written by `gen_context_inputs.py` with python `rfc8785`; file contents are the vector's literals (`uv run --with rfc8785 python crates/candler-core/tests/oracle/vectors/gen_context_inputs.py --check`).
#[test]
fn needs_inputs_are_served_from_both_manifest_lists() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 6);
    let vectors = input_vectors();
    let mut served_cases = 0_u32;
    for (n, vector) in (2_u32..).zip(tables_at(&toml::Value::Table(vectors), "vector")) {
        let held = store_inputs(&store, vector);
        let run = seal_with_inputs(
            &store,
            &template,
            n,
            &pairs(&held, false),
            &pairs(&held, true),
        );
        let wanted: Vec<&str> = tables_at(vector, "needs")
            .iter()
            .map(|k| k.as_str().expect("a kind"))
            .collect();
        let workspace = tempfile::tempdir().expect("a workspace");
        let context = context_of(&store, &run, &input_needs(&wanted), workspace.path());
        let title = text_at(vector, "title");

        let mut served: Vec<&str> = context.inputs().iter().map(|i| i.kind.as_str()).collect();
        served.sort_unstable();
        let mut expected_kinds = wanted.clone();
        expected_kinds.sort_unstable();
        assert_eq!(served, expected_kinds, "the kinds served: {title}");

        for entry in context.inputs() {
            let input = held
                .iter()
                .find(|h| h.kind == entry.kind.as_str())
                .expect("a held input");
            assert_eq!(
                entry.digest, input.digest,
                "digest of {}: {title}",
                input.kind
            );
            let tree = Path::new(&entry.path);
            assert!(
                tree.is_absolute() && tree.is_dir(),
                "a tree: {}",
                entry.path
            );
            let expected: BTreeSet<String> = input.files.iter().map(|(p, _)| p.clone()).collect();
            assert_eq!(file_set(tree), expected, "files of {}: {title}", input.kind);
            for (path, content) in &input.files {
                let file = tree.join(path);
                assert_eq!(
                    fs::read(&file).expect("a file reads"),
                    content.as_bytes(),
                    "bytes of {path}: {title}"
                );
                let mode = fs::metadata(&file).expect("a file").mode();
                assert_eq!(mode & 0o222, 0, "{path} is read-only: {title}");
            }
        }
        assert_eq!(
            context.context_digest().to_string(),
            text_at(vector, "context_digest"),
            "the context digest: {title}"
        );
        served_cases += 1;
    }
    assert_eq!(served_cases, 3, "the vectors the guard ran");
}

/// Guards: R01 §Evaluator protocol — a need that the run cannot meet is refused, naming the kind and the reason: a kind the manifest holds in neither list, the kind `build_inputs` even where the manifest holds it, and a kind whose digest has no list blob in the store, as on an imported run; no need is served as an empty list. Oracle: hand-written; the kinds and the reasons are the ones written below.
#[test]
fn needs_inputs_refused_when_the_run_cannot_serve_them() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 6);
    let list_blob = store
        .put_blob(b"[]", None)
        .expect("a blob stores")
        .to_string();
    let imported = sha256_of(b"an imported input").to_string();
    let run = seal_with_inputs(
        &store,
        &template,
        2,
        &[
            ("build_inputs".into(), list_blob),
            ("imported".into(), imported),
        ],
        &[],
    );
    let cases = [
        ("ghost", "is not an input of the run"),
        ("build_inputs", "is reserved for the image"),
        ("imported", "has no list blob in the store"),
    ];
    for (kind, reason) in cases {
        let error = assemble(&store, &run, &input_needs(&[kind]))
            .expect_err("a need the run cannot meet is refused");
        let text = error.to_string();
        assert!(
            text.contains(&format!("`{kind}`")) && text.contains(reason),
            "{kind}: `{text}` names the kind and `{reason}`"
        );
        assert!(
            !text.contains("unsupported"),
            "{kind}: `{text}` is a refusal, not an unsupported need"
        );
    }
}

/// Guards: R01 §Evaluator protocol — an input whose list blob does not hold the list its digest
/// names is refused as a non-canonical list, naming the kind, and is never served: the blob under
/// the digest key holds a valid list of an existing file with another sha256 than the one the
/// digest was made of. Oracle: hand-written; the two canonical list texts are written out below,
/// and the reason is the one text the refusal gives.
#[test]
fn needs_inputs_refused_when_the_list_blob_is_not_its_digests_list() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 6);
    let list_of = |content: &str| -> String {
        let file = store
            .put_blob(content.as_bytes(), None)
            .expect("a file blob stores");
        format!(r#"[{{"path":"a.txt","sha256":"{file}"}}]"#)
    };
    let digest = store
        .put_blob(list_of("one\n").as_bytes(), None)
        .expect("the list blob stores");
    let run = seal_with_inputs(
        &store,
        &template,
        2,
        &[("doc".into(), digest.to_string())],
        &[],
    );
    // The served list is intact before the overwrite, so the refusal below is the overwrite's.
    let workspace = tempfile::tempdir().expect("a workspace");
    context_of(&store, &run, &input_needs(&["doc"]), workspace.path());

    let blob = store.layout().blob(&digest);
    fs::remove_file(&blob).expect("the list blob is removed");
    fs::write(&blob, list_of("two\n")).expect("the list blob is overwritten");
    let error = assemble(&store, &run, &input_needs(&["doc"]))
        .expect_err("a list that is not its digest's is refused");
    let text = error.to_string();
    assert!(
        text.contains("`doc`") && text.contains("is not the canonical list of its digest"),
        "`{text}` names the kind and the non-canonical list"
    );
}

/// Guards: R01 §Evaluator protocol — a kind that declares the trace, or the raw streams, of a run that stores none of them is refused with the code `evaluation.run_part_missing`, naming the part and the run, and no context is made; the same run serves its manifest. Oracle: hand-written; the parts and the code are the ones written below, and the run is sealed over a manifest alone by the store's own writer.
#[test]
fn needs_parts_refused_when_the_run_cannot_serve_them() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 6);
    let bare = seal_with_inputs(&store, &template, 2, &[], &[]);
    assert!(
        !store.layout().trace(&bare).exists() && !store.layout().raw_dir(&bare).exists(),
        "the run stores neither a trace nor a raw stream"
    );
    for part in ["trace", "raw"] {
        let error = assemble(&store, &bare, &needs_declaring(&[part]))
            .expect_err("a part the run lacks is refused");
        assert_eq!(
            error.code().as_str(),
            "evaluation.run_part_missing",
            "{part}"
        );
        assert!(
            error.to_string().contains(&format!("`{part}`"))
                && error.to_string().contains(&bare.to_string()),
            "`{error}` names the part `{part}` and the run"
        );
    }
    let workspace = tempfile::tempdir().expect("a workspace");
    let context = context_of(
        &store,
        &bare,
        &needs_declaring(&["manifest"]),
        workspace.path(),
    );
    let manifest = context.manifest().expect("the manifest is always held");
    assert_eq!(
        manifest.sha256,
        sha256_of(&fs::read(store.layout().manifest(&bare)).expect("the stored manifest reads")),
        "the manifest copy holds the stored manifest's bytes"
    );
}

/// Guards: R9 — an entry of a run's `raw/` directory that is not a finished raw file `<stream>.jsonl.gz` of a stream (a stray note, an unfinished `.jsonl`, a `.jsonl.gz` whose stem is no stream name) refuses the context with the code `candler.internal` naming the entry, so a damaged `raw/` is never served as fewer streams under a valid-looking digest; the run without the entry is served in full. Oracle: hand-written; the entry names and the code are the ones written below, and the entries are written into a run's `raw/` here.
#[test]
fn a_stray_entry_in_raw_refuses_the_context() {
    let (_keep, store) = mini_copy();
    let run = key_of(&store, 6);
    let raw = store.layout().raw_dir(&run);
    let stored = fs::read_dir(&raw)
        .expect("the run stores raw streams")
        .count();
    assert!(stored > 0, "the run stores raw streams");
    let needs = needs_declaring(&["raw"]);
    assert!(
        assemble(&store, &run, &needs).is_ok(),
        "the run serves its streams before the stray entry is written"
    );
    for stray in ["notes.txt", "agent_stream.jsonl", "Bad Name.jsonl.gz"] {
        let path = raw.join(stray);
        fs::write(&path, b"x").expect("the stray entry is written");
        let error = assemble(&store, &run, &needs).expect_err("a stray entry is refused");
        assert_eq!(error.code().as_str(), "candler.internal", "{stray}");
        assert!(
            error.to_string().contains(stray),
            "`{error}` names the entry `{stray}`"
        );
        fs::remove_file(&path).expect("the stray entry is removed");
    }
}

/// Guards: R1 — a `ContextError::Store` over a sealed-run refusal answers through the walk of
/// causes with the code and the side of the error it wraps, and its own impl answers with the same
/// pair. This is the case of `ContextError::Store` that `guard_refusal_codes` leaves to this unit,
/// since the enum is private to the core. Oracle: the row `store.run_sealed` of
/// `docs/contract/codes.toml`, written here by hand (code `store.run_sealed`, side `environment`).
/// Bite: make `ContextError`'s `Refusal` impl answer for `Store` with its own fallback code instead
/// of delegating.
#[test]
fn a_context_error_over_a_store_refusal_answers_with_the_code_of_the_store() {
    let error = ContextError::Store(crate::store::StoreError::RunSealed {
        run: "r".to_owned(),
    });
    let wrapper: &(dyn std::error::Error + 'static) = &error;
    let found = crate::refusal::find(wrapper).expect("the walk finds a refusal");
    assert_eq!(
        (found.code().as_str(), found.side().as_str()),
        ("store.run_sealed", "environment"),
        "the record the walk finds"
    );
    assert_eq!(
        (error.code().as_str(), error.side().as_str()),
        ("store.run_sealed", "environment"),
        "the wrapper's own answer"
    );
}

/// One row of the file-rule table: artifact globs, the files the agent leaves (each holds its own
/// path as bytes), and the hand-listed set of paths that the context carries.
struct Case {
    name: &'static str,
    globs: &'static [&'static str],
    stored: &'static [&'static str],
    kept: &'static [&'static str],
}

/// The file-rule table; the sets in `kept` are written by hand from R03's file rule.
const CASES: &[Case] = &[
    Case {
        name: "a nested match counts",
        globs: &["outputs/**"],
        stored: &["a.py", "sub/deep/b.py", "sub/c.json"],
        kept: &["a.py", "sub/c.json", "sub/deep/b.py"],
    },
    Case {
        name: "AppleDouble files are dropped",
        globs: &["outputs/**"],
        stored: &["domain.py", "._domain.py", "sub/._b.py", "sub/b.py"],
        kept: &["domain.py", "sub/b.py"],
    },
    Case {
        name: ".DS_Store is dropped",
        globs: &["outputs/**"],
        stored: &["x.py", ".DS_Store", "sub/.DS_Store"],
        kept: &["x.py"],
    },
    Case {
        name: "a hidden directory below a nested path is dropped",
        globs: &["outputs/**"],
        stored: &["sub/.hidden/y.py", "sub/z.py"],
        kept: &["sub/z.py"],
    },
    Case {
        name: "an empty outputs gives no artifact and no error",
        globs: &["outputs/**"],
        stored: &[],
        kept: &[],
    },
    Case {
        name: "a literal dot file is kept by its own glob and not by another",
        globs: &["outputs/**", "outputs/.env"],
        stored: &[".env", "a/.env", "x"],
        kept: &[".env", "x"],
    },
    Case {
        name: "a glob keeps only what it matches",
        globs: &["outputs/*.py"],
        stored: &["a.py", "sub/b.py", "c.json"],
        kept: &["a.py"],
    },
];

/// Guards: R9 — the paths of a materialised context and the paths its digest covers are exactly the
/// files the file rule keeps: a nested match counts, `._*` and `.DS_Store` are dropped unless a glob names them, and an empty
/// `outputs/` gives no artifact and no error. Each run is sealed beside a run of the mini-corpus with the case's files, each
/// holding its own path as bytes. Oracle: hand-listed path sets, and the digest of a context built
/// from the listed paths and the literal bytes. Bite: let the rule keep `._*` files, or drop a
/// nested match.
#[test]
fn the_file_rule_decides_the_paths_and_the_digest() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 12);
    for (n, case) in (2_u32..).zip(CASES) {
        let stored: Vec<File> = case
            .stored
            .iter()
            .map(|path| File {
                path,
                bytes: path.as_bytes(),
            })
            .collect();
        let run = seal_workspace(&store, &template, n, &stored);
        let workspace = tempfile::tempdir().expect("a workspace");
        let context = context_of(&store, &run, &needs_of(case.globs), workspace.path());
        let expected: BTreeSet<String> = case.kept.iter().map(|p| (*p).to_owned()).collect();
        assert_eq!(
            file_set(&workspace.path().join("outputs")),
            expected,
            "materialised files: {}",
            case.name
        );
        let artifacts: BTreeSet<String> = context
            .artifacts()
            .iter()
            .map(|a| a.path.to_string())
            .collect();
        assert_eq!(artifacts, expected, "digest path list: {}", case.name);
        let mut builder = RunContext::builder()
            .run(run.clone())
            .root("/unused".into());
        for path in case.kept {
            builder = builder.artifact(ContextArtifact::new(
                RelPath::from_str(path).expect("a path"),
                String::from("/unused"),
                Digest::of_bytes(path.as_bytes()),
            ));
        }
        assert_eq!(
            context.context_digest(),
            builder.build().expect("a context").context_digest(),
            "digest: {}",
            case.name
        );
    }
}

/// Guards: R9 and I11 — a file of a sealed run is materialised as a private read-only copy, not a
/// link: a fresh inode with one link and mode `0444`, while the store blob keeps its own inode and
/// mode `0444`. Oracle: `stat` of the copy and of the blob.
/// Bite: link the blob into the workspace instead of copying it.
#[test]
fn a_materialised_file_is_a_private_read_only_copy() {
    let (_keep, store) = mini_copy();
    let template = key_of(&store, 12);
    let run = seal_workspace(
        &store,
        &template,
        2,
        &[File {
            path: "plain.py",
            bytes: b"plain.py",
        }],
    );
    let workspace = tempfile::tempdir().expect("a workspace");
    context_of(&store, &run, &needs_of(&["outputs/**"]), workspace.path());

    let copy = fs::metadata(workspace.path().join("outputs/plain.py")).expect("a copy");
    let blob = fs::metadata(store.blob_path(&Digest::of_bytes(b"plain.py"))).expect("a blob");
    assert_eq!(copy.mode() & 0o777, 0o444, "the mode of the copy");
    assert_eq!(copy.nlink(), 1, "the copy has one link");
    assert_ne!(copy.ino(), blob.ino(), "the copy is not the blob");
    assert_eq!(blob.nlink(), 1, "the blob gained no link");
    assert_eq!(blob.mode() & 0o777, 0o444, "the mode of the blob");
}
