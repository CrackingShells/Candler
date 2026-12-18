//! The import of the mini-corpus into a store, for the unit tests that read stored runs. In-crate
//! only: it names `legacy::import`, which a unit test reaches as a sibling.

use std::path::{Path, PathBuf};

use crate::store::Store;
use crate::test_support::legacy::import::{copy_tree, import_with_reader, mini};
use crate::test_support::template::{binary_key, keyed_dir, tree_key};

/// Imports the mini-corpus into a new store at `dir`, an empty directory, and returns it.
///
/// # Panics
///
/// Panics when the store cannot be made or the corpus does not import.
pub(crate) fn mini_into(dir: &Path) -> Store {
    let store = Store::init(dir).expect("the store initialises");
    import_with_reader(&mini(), &store).expect("the corpus imports");
    store
}

/// A store that holds the import of the mini-corpus, and the directory that keeps it alive.
///
/// # Panics
///
/// As [`mini_into`].
pub(crate) fn mini_copy() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let store = mini_into(dir.path());
    (dir, store)
}

/// Copies the import of the mini-corpus into `dest`, an empty directory, and opens it as a store.
/// The import runs once for each build of the tests, into a template keyed by the test binary and
/// by the corpus; every later test copies it.
///
/// # Panics
///
/// Panics when the template cannot be built or copied.
pub(crate) fn mini_copy_into(dest: &Path) -> Store {
    let key = format!("{}{}", binary_key(), tree_key(&mini()));
    let scratch: PathBuf =
        option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let template = keyed_dir(&scratch, "mini-store", &key, |dir| {
        mini_into(dir);
    });
    copy_tree(&template, dest);
    Store::open(dest).expect("the copied store opens")
}
