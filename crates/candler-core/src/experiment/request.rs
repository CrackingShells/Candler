//! What a caller asks of an experiment: the file and the values that replace the file's.

use std::path::{Path, PathBuf};

use candler_schemas::execution::ExperimentFile;
use candler_schemas::primitives::FieldPath;

use crate::experiment;
use crate::ops::error::OpError;
use crate::ops::refusal::OpRefusal;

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
    /// Reads the experiment file, and answers with it and the directory it is in, which the
    /// file's own relative paths start from. `cwd` is the caller's working directory.
    ///
    /// # Errors
    /// [`OpError::Coded`] when the file cannot be read or is not an experiment.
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
        Ok((file, dir))
    }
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
