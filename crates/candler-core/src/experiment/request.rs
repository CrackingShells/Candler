//! What a caller asks of an experiment: the file and the values that replace the file's.

use std::path::{Path, PathBuf};

use candler_schemas::execution::{ExecutionError, ExperimentFile, Level, retired_treatment_form};
use candler_schemas::primitives::FieldPath;
use candler_schemas::refusal::pointer_of;

use crate::experiment;
use crate::ops::error::OpError;
use crate::ops::refusal::{FieldLocation, OpRefusal};
use crate::resolve;
use crate::resolve::layers::Resolution;
use crate::resolve::preflight::ResolveError;
use crate::resolve::steps::env::EnvRefusal;
use crate::runner::plan::{PlanError, experiment_of};

/// A request for an experiment, as resolving or running it takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentRequest {
    /// The experiment file. A relative path is relative to the caller's working directory.
    pub experiment: PathBuf,
    /// The values that replace the file's: where both give a path, the one here wins. Each is a
    /// path and its value as text, read as JSON when it is JSON and as the text itself
    /// otherwise. A relative location among them is relative to the caller's working directory,
    /// not to the file's.
    pub overrides: Vec<(FieldPath, String)>,
}

impl ExperimentRequest {
    /// Reads the experiment file and checks its factors, and answers with it and the directory
    /// it is in, which the file's own relative paths start from. `cwd` is the caller's working
    /// directory.
    ///
    /// # Errors
    /// [`OpError::Coded`] when the file cannot be read, is not an experiment or has a factor over a
    /// setting.
    pub fn read(&self, cwd: &Path) -> Result<(ExperimentFile, PathBuf), OpError> {
        let path = self.experiment.as_path();
        let location = cwd.join(path);
        let file = experiment::read(&location)
            .map_err(|e| {
                OpError::refused_by(OpRefusal::ExperimentUnreadable {
                    path: path.display().to_string(),
                    detail: e.to_string(),
                })
                .with_file(path)
            })?
            .map_err(|e| {
                OpError::refused_by(e)
                    .led_by(format!("{} is not an experiment: ", path.display()))
                    .with_file(path)
            })?;
        let dir = location
            .parent()
            .map_or_else(|| cwd.to_path_buf(), Path::to_path_buf); // BORROW: the directory is owned
        check_factors(&file)?;
        Ok((file, dir))
    }
}

/// The path of the setting the `source` of a reference replaces; `--set` refuses it by name.
const RETIRED_TREATMENT_SOURCE: &str = concat!("request.", "treatment_source");

/// The refusal of a plan, placed where the experiment file writes the fault when it can be told:
/// a setting a factor varies is placed at the `path` of that factor.
#[must_use]
pub fn refuse_plan(error: PlanError, file: &ExperimentFile) -> OpError {
    let pointer = if let PlanError::SettingAsFactor { path } = &error {
        factor_pointer(file, path.as_str())
    } else {
        None
    };
    let refused = OpError::refused_by(error);
    match pointer {
        Some(pointer) => refused.with_pointer(pointer),
        None => refused,
    }
}

/// The pointer to the `path` of the factor that holds the setting `setting`: the factor whose path
/// is the setting's or one of its ancestors.
fn factor_pointer(file: &ExperimentFile, setting: &str) -> Option<String> {
    let setting = setting.parse::<FieldPath>().ok()?;
    let index = file
        .factors()
        .iter()
        .position(|factor| setting.starts_with(&factor.path))?;
    Some(pointer_of(["factors", index.to_string().as_str(), "path"]))
}

/// Refuses an experiment that has a factor over a setting, before anything is resolved: the same
/// refusal the plan makes, reached without the resolution it would need, so that nothing has been
/// built for an experiment that cannot run. The treatment, `request.treatment`, is the one setting
/// admitted as a factor: its levels are resolved one by one before the plan, so a level without a
/// resolution at this point is not a refusal of the file.
///
/// # Errors
/// [`OpError::Coded`] with [`PlanError::SettingAsFactor`] when a factor varies a setting.
fn check_factors(file: &ExperimentFile) -> Result<(), OpError> {
    // Only a setting factor is refused here; every other error the empty resolution gives, such as
    // a treatment level it does not resolve, is the plan's to report once the levels are resolved.
    if let Err(error @ PlanError::SettingAsFactor { .. }) =
        experiment_of(file, &Resolution::default())
    {
        return Err(refuse_plan(error, file));
    }
    Ok(())
}

/// Refuses a `--set` path under `request` that is not one of the request settings, or below one.
fn check_request_key(path: &FieldPath) -> Result<(), OpRefusal> {
    let mut segments = path.segments();
    let under_request = segments.next() == Some("request") && segments.next().is_some();
    let known = resolve::paths::request_keys::<2>().iter().any(|key| {
        key.parse::<FieldPath>()
            .is_ok_and(|known| path.starts_with(&known))
    });
    if under_request && !known {
        return Err(OpRefusal::UnknownRequestKey {
            path: path.to_string(),
        });
    }
    Ok(())
}

/// Refuses a path that no path class of the surface knows, naming it and where it was written.
fn check_known(path: &FieldPath, location: FieldLocation) -> Result<(), OpRefusal> {
    if resolve::layers::is_known_path(path) {
        return Ok(());
    }
    Err(OpRefusal::UnknownFieldPath {
        path: path.to_string(),
        location,
    })
}

/// The leaves of a table level, each as the keys that lead to it from the table: a leaf is any
/// value that is not a table.
fn leaves(
    table: &serde_json::Map<String, serde_json::Value>,
    keys: &mut Vec<String>,
    out: &mut Vec<Vec<String>>,
) {
    for (key, value) in table {
        keys.push(key.clone()); // BORROW: the walk owns the keys it has passed
        if let serde_json::Value::Object(inner) = value {
            leaves(inner, keys, out);
        } else {
            out.push(keys.clone()); // BORROW: the list owns its keys
        }
        keys.pop();
    }
}

/// Refuses an experiment file that writes a path no path class knows: a key of `[fixed]`, the
/// `path` of a factor, or a leaf of a table level.
///
/// # Errors
/// [`OpRefusal::UnknownFieldPath`] for the first such path.
pub fn check_file_paths(file: &ExperimentFile) -> Result<(), OpRefusal> {
    for path in file.fixed().keys() {
        check_known(path, FieldLocation::Fixed)?;
    }
    for (index, factor) in file.factors().iter().enumerate() {
        for (level_index, level) in factor.levels.iter().enumerate() {
            if let Level::Fill(table) = level {
                let mut found = Vec::new();
                leaves(table, &mut Vec::new(), &mut found);
                for keys in found {
                    let text = format!("{}.{}", factor.path, keys.join("."));
                    if let Ok(path) = text.parse::<FieldPath>() {
                        let location = FieldLocation::Factor {
                            index,
                            leaf: Some((level_index, keys)),
                        };
                        check_known(&path, location)?;
                    }
                }
            } else {
                check_known(&factor.path, FieldLocation::Factor { index, leaf: None })?;
            }
        }
    }
    Ok(())
}

/// Refuses the `--set` paths that name a retired setting, a key under `request` that no request
/// setting has, or a path no path class knows.
///
/// # Errors
/// [`OpError::Coded`] for the first such path.
pub fn check_set_paths(fields: &[(FieldPath, String)]) -> Result<(), OpError> {
    for (path, text) in fields {
        if let Some(form) = retired_treatment_form(path) {
            let held = serde_json::from_str::<serde_json::Value>(text).ok();
            return Err(OpError::refused_by(ExecutionError::treatment_form_retired(
                form,
                held.as_ref(),
            )));
        }
        if path.as_str() == RETIRED_TREATMENT_SOURCE {
            return Err(OpError::refused_by(OpRefusal::RetiredSetting {
                path: RETIRED_TREATMENT_SOURCE.to_owned(), // BORROW: the refusal owns its path
            }));
        }
        check_request_key(path).map_err(OpError::refused_by)?;
        check_known(path, FieldLocation::Set).map_err(OpError::refused_by)?;
    }
    Ok(())
}

/// Refuses the first of `paths` that names `env`, which only the `[env]` table sets.
///
/// # Errors
/// [`OpError::Coded`] with [`EnvRefusal::Source`] for the first such path.
pub fn check_env_source<'a>(paths: impl IntoIterator<Item = &'a FieldPath>) -> Result<(), OpError> {
    paths
        .into_iter()
        .find(|path| EnvRefusal::is_env_path(path))
        .map_or(Ok(()), |path| {
            Err(OpError::refused_by(ResolveError::Env(EnvRefusal::Source {
                path: path.to_string(),
            })))
        })
}

#[cfg(test)]
mod tests {
    use super::ExperimentRequest;

    /// Guards: a relative experiment path is read under the caller's working directory, not the
    /// process's, and the directory answered is the one the file is in.
    /// Oracle: the file is written by hand into a new directory that is not the process's.
    /// Bite: read the path as given.
    #[test]
    fn a_relative_experiment_is_read_under_the_callers_directory() {
        let cwd = tempfile::tempdir().expect("a directory");
        std::fs::write(
            cwd.path().join("study.toml"),
            "schema = \"experiment/1\"\nreplicates = 1\n[budget.per_run]\nwall_s = 5\n\n[harness]\nname = \"h\"\n",
        )
        .expect("an experiment file");
        let request = ExperimentRequest {
            experiment: "study.toml".into(),
            overrides: Vec::new(),
        };
        let (_, dir) = request
            .read(cwd.path())
            .expect("the file under the directory");
        assert_eq!(dir, cwd.path());
    }
}
