//! The manifest of a run and the comparison of runs.

pub mod compare;
pub(crate) mod refusal;

use std::collections::BTreeSet;

use candler_schemas::execution::RunManifest;
use candler_schemas::primitives::FieldPath;

/// The factor paths of a manifest, as the readers have read them: the sorted union of the leaves
/// its `treatment` record owns.
///
/// This is the record accessor of the `manifest_v2` leaf. `readers` owns it: each reader moves to
/// the record's `owns` and `level`, and this function goes.
#[must_use]
pub fn factors_of(manifest: &RunManifest) -> Vec<FieldPath> {
    let owned: BTreeSet<&FieldPath> = manifest
        .treatment()
        .iter()
        .flat_map(|entry| &entry.owns)
        .collect();
    owned.into_iter().cloned().collect() // BORROW: the list owns its paths
}
