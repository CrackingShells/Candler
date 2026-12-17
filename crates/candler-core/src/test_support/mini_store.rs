//! The import of the mini-corpus into a store, for the unit tests that read stored runs. In-crate
//! only: it names `legacy::import`, which a unit test reaches as a sibling.

use std::path::Path;

use crate::store::Store;
use crate::test_support::legacy::import::{import_with_reader, mini};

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
