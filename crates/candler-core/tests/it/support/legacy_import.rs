//! What the guards of the legacy import share beyond [`crate::legacy`]: the mini-corpus copied into
//! a store. It needs `CARGO_TARGET_TMPDIR`, which only an integration-test binary has, so it stays
//! here and the rest of the chain is re-exported.
use std::path::Path;

use candler_core::store::Store;
use candler_test_core::fixtures::template::{binary_key, keyed_dir, tree_key};

pub use crate::legacy::import::*;

/// Copies the import of the mini-corpus into `dest`, an empty directory, and opens it as a store.
/// The import runs once for each build of the tests, into a template that is keyed by the test
/// binary and by the corpus; every later test copies it.
///
/// # Panics
///
/// Panics when the template cannot be built or copied.
pub fn mini_copy_into(dest: &Path) -> Store {
    let key = format!("{}{}", binary_key(), tree_key(&mini()));
    let template = keyed_dir(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "mini-store",
        &key,
        |dir| {
            let store = Store::init(dir).expect("the store initialises");
            import_with_reader(&mini(), &store).expect("the corpus imports");
        },
    );
    copy_tree(&template, dest);
    Store::open(dest).expect("the copied store opens")
}

/// A store that holds the import of the mini-corpus, and the directory that keeps it alive.
///
/// # Panics
///
/// As [`mini_copy_into`].
#[must_use]
pub fn mini_copy() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let store = mini_copy_into(dir.path());
    (dir, store)
}

