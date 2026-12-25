//! The experiment files of a project and of the paths a caller names, each with the stored runs
//! that match it.
//!
//! The roots are `<project root>/experiments/`, the project being the one `candler.toml` names,
//! else `<working directory>/experiments/`, and each path given. A directory is walked for
//! `*.toml` in sorted order and a file is read as it is. Nothing is skipped silently: a file that
//! does not read as `experiment/1` is a skipped entry with the error's text, and so is a symbolic
//! link, which is never followed out of a root.
//!
//! An experiment's entry counts the cells the file declares and the sealed stored runs that match
//! it. A run matches when it records, for every value one cell of the file declares, that value at
//! that path; a setting is no part of a cell and is not compared. The experiment digest a manifest
//! records needs a preflight, which a listing does not run, so two files that declare the same
//! values count the same runs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use candler_schemas::execution::ExperimentFile;
use candler_schemas::listing::ListedExperiment;
use candler_schemas::primitives::FieldPath;
use serde_json::Value;

use crate::resolve::layers::is_setting;
use crate::store::Store;

/// The directory of a project that holds its experiments.
const EXPERIMENTS: &str = "experiments";

/// The roots to list: the project's `experiments/` (or the working directory's, with no project)
/// and each path given, made absolute against `cwd`.
fn list_roots(project_root: Option<&Path>, cwd: &Path, given: &[PathBuf]) -> Vec<PathBuf> {
    let base = project_root.unwrap_or(cwd);
    let mut roots = vec![base.join(EXPERIMENTS)];
    roots.extend(given.iter().map(|path| cwd.join(path)));
    roots
}

/// Adds the `*.toml` files under `dir` to `found`, each with the reason it is skipped before it is
/// read, if there is one. A symbolic link is listed and not followed.
fn walk(dir: &Path, found: &mut BTreeMap<PathBuf, Option<String>>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        let is_toml = path.extension().is_some_and(|ext| ext == "toml");
        if meta.file_type().is_symlink() {
            if is_toml || path.is_dir() {
                found.insert(
                    path,
                    Some("a symbolic link, which is not followed".to_owned()), // BORROW: the entry owns its text
                );
            }
        } else if meta.is_dir() {
            walk(&path, found);
        } else if is_toml {
            found.insert(path, None);
        }
    }
}

/// The recorded values, by path, of each sealed run of the store whose manifest can be read. No
/// store is no run.
fn readable_run_values(root: &Path) -> Vec<BTreeMap<FieldPath, Value>> {
    let Ok(store) = Store::open(root) else {
        return Vec::new();
    };
    let Ok(entries) = store.runs() else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|entry| entry.done)
        .filter_map(|entry| store.read_manifest(&entry.key).ok())
        .map(|manifest| {
            manifest
                .comparable()
                .values()
                .iter()
                .filter_map(|resolved| {
                    // BORROW: .clone() gives the map its own path and value
                    let value = resolved.value()?.as_value().clone();
                    Some((resolved.path().clone(), value))
                })
                .collect()
        })
        .collect()
}

/// How many of `runs` match a cell of `file`.
fn matching_runs(file: &ExperimentFile, runs: &[BTreeMap<FieldPath, Value>]) -> usize {
    let cells = file.cells();
    runs.iter()
        .filter(|run| {
            cells.iter().any(|cell| {
                cell.values.iter().all(|declared| {
                    is_setting(declared.path())
                        || declared
                            .value()
                            .is_some_and(|value| run.get(declared.path()) == Some(value.as_value()))
                })
            })
        })
        .count()
}

/// The entry of the file at `path`, which `skipped` already gives a reason to skip or not.
fn entry_of(
    path: &Path,
    skipped: Option<String>,
    runs: &[BTreeMap<FieldPath, Value>],
) -> ListedExperiment {
    let read = match skipped {
        Some(reason) => Err(reason),
        None => match super::read(path) {
            Ok(read) => read.map_err(|error| error.to_string()),
            Err(error) => Err(error.to_string()),
        },
    };
    let path = path.display().to_string();
    match read {
        Ok(file) => ListedExperiment::Experiment {
            path,
            cells: u64::try_from(file.cells().len()).unwrap_or(u64::MAX),
            runs: u64::try_from(matching_runs(&file, runs)).unwrap_or(u64::MAX),
        },
        Err(reason) => ListedExperiment::Skipped { path, reason },
    }
}

/// The files under the project's `experiments/` and under the paths `given`, relative to `cwd`,
/// in the order of their paths, with the runs of the store at `store_root` that match each.
pub(crate) fn list_files(
    project_root: Option<&Path>,
    cwd: &Path,
    given: &[PathBuf],
    store_root: Option<&Path>,
) -> Vec<ListedExperiment> {
    let mut files: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
    for root in list_roots(project_root, cwd, given) {
        if root.is_dir() {
            walk(&root, &mut files);
        } else if root.exists() || given.iter().any(|path| cwd.join(path) == root) {
            files.entry(root).or_insert(None);
        }
    }
    let runs = store_root.map_or_else(Vec::new, readable_run_values);
    files
        .into_iter()
        .map(|(path, skipped)| entry_of(&path, skipped, &runs))
        .collect()
}
