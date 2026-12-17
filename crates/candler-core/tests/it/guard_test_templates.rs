#![cfg(test)]
//! Guards for the templates the test support keeps on disk: a directory is built once for a key,
//! a new key builds a new one and removes the old, and the key of a tree follows its bytes.

use std::cell::Cell;
use std::fs;

use candler_test_core::fixtures::template::{built_in_place, keyed_dir, tree_key};

/// Guards: a template is built once for as long as its key holds, and a changed key builds again
/// and removes the directory of the old key. Oracle: the count of builds the closures make, and
/// the directory names under `templates/`.
/// Bite: a `keyed_dir` that builds on every call makes the second count 2, not 1.
#[test]
fn a_template_is_built_once_per_key_and_the_old_key_is_removed() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let builds = Cell::new(0_u32);
    let build = |dir: &std::path::Path| {
        builds.set(builds.get() + 1);
        fs::write(dir.join("made"), "x").expect("a file");
    };
    let first = keyed_dir(scratch.path(), "t", "k1", build);
    let again = keyed_dir(scratch.path(), "t", "k1", build);
    assert_eq!(first, again, "the same key names the same directory");
    assert_eq!(builds.get(), 1, "a second test copies and does not build");
    assert!(
        first.join("made").is_file(),
        "the template holds what the build made"
    );

    let second = keyed_dir(scratch.path(), "t", "k2", build);
    assert_eq!(builds.get(), 2, "a changed key builds again");
    assert!(second.join("made").is_file());
    assert!(!first.exists(), "the directory of the old key is removed");
    let other = keyed_dir(scratch.path(), "u", "k1", build);
    assert!(
        second.exists() && other.exists(),
        "a template of another name is left alone"
    );
}

/// Guards: the key of a tree changes with a file's bytes, its path and a new file.
/// Oracle: the keys of four trees, compared with each other.
/// Bite: a key over the paths alone gives the first two trees one key.
#[test]
fn the_key_of_a_tree_follows_its_files() {
    let key = |files: &[(&str, &str)]| {
        let dir = tempfile::tempdir().expect("a directory");
        for (path, text) in files {
            let at = dir.path().join(path);
            fs::create_dir_all(at.parent().expect("a parent")).expect("a directory");
            fs::write(at, text).expect("a file");
        }
        tree_key(dir.path())
    };
    let base = key(&[("a/x.lock", "1")]);
    assert_eq!(
        base,
        key(&[("a/x.lock", "1")]),
        "the same files, the same key"
    );
    assert_ne!(
        base,
        key(&[("a/x.lock", "2")]),
        "a changed lock changes the key"
    );
    assert_ne!(
        base,
        key(&[("a/y.lock", "1")]),
        "a renamed file changes the key"
    );
    assert_ne!(
        base,
        key(&[("a/x.lock", "1"), ("b", "")]),
        "a new file changes the key"
    );
}

/// Guards: an environment built in place is built again, from an empty directory, when it is not
/// marked done; a finished one is left alone; and a directory a dead process left half built is
/// removed by the next build. A half-built virtual environment that a rebuild trusts sends `uv`
/// into the interpreter its leftover `bin/python` points at.
/// Oracle: the build count, what each build finds in its directory, and the directory names under
/// `templates/`.
/// Bite: a `built_in_place` that trusts an existing directory makes the second count 1, not 2; one
/// that builds into it as it is lets the second build find the first build's `half`.
#[test]
fn a_build_in_place_resumes_until_it_is_done() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let builds = Cell::new(0_u32);
    let found_leftovers = Cell::new(false);
    let done = |dir: &std::path::Path| dir.join("ready").is_file();
    let build = |dir: &std::path::Path| {
        builds.set(builds.get() + 1);
        if builds.get() == 1 {
            fs::write(dir.join("half"), "").expect("a half-built file");
        } else {
            found_leftovers.set(dir.join("half").exists());
            fs::write(dir.join("ready"), "").expect("a marker");
        }
    };
    let first = built_in_place(scratch.path(), "e", "k1", done, build);
    assert_eq!(builds.get(), 1, "the first build was killed before `ready`");
    let leftover = scratch.path().join("templates/e-k0.partial-2147483646");
    fs::create_dir_all(&leftover).expect("a leftover of a dead process");
    let again = built_in_place(scratch.path(), "e", "k1", done, build);
    assert_eq!(first, again);
    assert_eq!(
        builds.get(),
        2,
        "a directory without `ready` is built again"
    );
    assert!(
        !found_leftovers.get(),
        "the rebuild starts from an empty directory"
    );
    built_in_place(scratch.path(), "e", "k1", done, build);
    assert_eq!(builds.get(), 2, "a finished directory is left alone");
    assert!(
        !leftover.exists(),
        "the leftover of a dead process is removed"
    );
}
