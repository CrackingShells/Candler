//! What a caller asks of an experiment: the file and the values that replace the file's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;

use candler_harness::driver::HarnessDriver;

use candler_schemas::execution::paths;
use candler_schemas::execution::{
    ExecutionError, ExperimentFile, Level, retired_treatment_form, takes_reference,
};
use candler_schemas::primitives::FieldPath;
use candler_schemas::refusal::pointer_of;
use candler_schemas::values::JsonValue;

use crate::experiment;
use crate::experiment::inputs::ResolvedInputs;
use crate::jobs::model::JobSpec;
use crate::jobs::orchestrate::session::EnvSecrets;
use crate::ops::error::OpError;
use crate::ops::refusal::{FieldLocation, OpRefusal};
use crate::resolve;
use crate::resolve::layers::{FileValues, Resolution, ResolveInput};
use crate::resolve::preflight::ResolveError;
use crate::resolve::reference::PinStore;
use crate::resolve::steps::env::EnvRefusal;
use crate::runner::plan::{Force, Levels, PlanCtx, PlanError, PlanMode, experiment_of, plan_runs};
use crate::runner::references::Resolved;
use crate::store::Store;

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
fn refuse_plan(error: PlanError, file: &ExperimentFile) -> OpError {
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
fn check_file_paths(file: &ExperimentFile) -> Result<(), OpRefusal> {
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
fn check_set_paths(fields: &[(FieldPath, String)]) -> Result<(), OpError> {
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
fn check_env_source<'a>(paths: impl IntoIterator<Item = &'a FieldPath>) -> Result<(), OpError> {
    paths
        .into_iter()
        .find(|path| EnvRefusal::is_env_path(path))
        .map_or(Ok(()), |path| {
            Err(OpError::refused_by(ResolveError::Env(EnvRefusal::Source {
                path: path.to_string(),
            })))
        })
}

/// The input with the agent's declared inputs as the setting `request.inputs`, which the image
/// step merges into the `inputs` root. No agent input sets nothing.
pub(crate) fn with_declared_inputs(
    verb: &'static str,
    mut input: ResolveInput,
    declared: &ResolvedInputs,
) -> Result<ResolveInput, OpError> {
    if declared.agent.is_empty() {
        return Ok(input);
    }
    let value = json_of(verb, &declared.agent)?;
    let path = path_of(paths::REQUEST_INPUTS)?;
    match input.file.as_mut() {
        Some(file) => file.values.push((path, value)),
        None => input = input.file(FileValues::new(vec![(path, value)])),
    }
    Ok(input)
}

/// Plans the runs without the experiment lock and builds the job's spec: the agent's input files
/// are mounted into every run and the evaluator-only inputs are listed for the manifest.
pub(crate) fn plan_job(
    store: &Store,
    file: &ExperimentFile,
    resolved: Vec<Resolved>,
    pins: &PinStore,
    force: bool,
    declared: ResolvedInputs,
    // TRAIT_OBJECT: the registry selects the driver at runtime
    driver: &Arc<dyn HarnessDriver>,
) -> Result<JobSpec, OpError> {
    let pinned = || Levels::from(resolved.as_slice()).with_store(pins);
    let experiment = experiment_of(file, pinned()).map_err(|e| refuse_plan(e, file))?;
    let ctx = PlanCtx {
        store: store.clone(), // BORROW: the context owns its handle on the store
        experiment_lock: store.layout().experiment_lock(&experiment),
        secrets_present: EnvSecrets::new(file.secrets()).present(),
        driver: Some(Arc::clone(driver)), // BORROW: the context shares the driver the collision check reads
        input_targets: declared.targets.clone(), // BORROW: the context owns the paths the inputs mount
    };
    let mode = if force { Force::Yes } else { Force::No };
    let outcome =
        plan_runs(&ctx, file, pinned(), mode, PlanMode::Check).map_err(|e| refuse_plan(e, file))?;
    Ok(JobSpec {
        experiment: file.clone(), // BORROW: the spec owns its file
        resolutions: resolved,
        plans: outcome.plans,
        budget: file.budget().clone(), // BORROW: the spec owns its budget
        force,
        inputs: declared.mounts,
        evaluation_inputs: declared.evaluators,
    })
}

/// The value `text` stands for: JSON when it parses as JSON, else the text itself.
fn value_of(text: &str) -> Result<JsonValue, OpError> {
    let json = serde_json::from_str::<serde_json::Value>(text)
        .unwrap_or_else(|_| serde_json::Value::String(text.to_owned())); // BORROW: the value owns its text
    JsonValue::new(json).map_err(OpError::refused_by)
}

/// `value` as the value of a setting.
///
/// # Errors
/// [`OpError`] when it cannot be written as one; a failure to serialise names the caller's `verb`.
fn json_of<T: serde::Serialize>(verb: &'static str, value: &T) -> Result<JsonValue, OpError> {
    let json = serde_json::to_value(value).map_err(|e| OpError::failed(verb, e))?;
    JsonValue::new(json).map_err(OpError::refused_by)
}

/// The field path `text` writes.
///
/// # Errors
/// [`OpError::Coded`] when `text` is not a field path.
fn path_of(text: &str) -> Result<FieldPath, OpError> {
    FieldPath::from_str(text).map_err(OpError::refused_by)
}

/// What the experiment file and the overrides ask for, as the input of a resolution: the file's
/// fixed values, the setting `request.harness` it names, and the overrides `fields` as explicit
/// values. A location setting (the build requirements, lock, Dockerfile and context) is relative
/// to the file's directory `experiment_dir` when the file writes it, and to the working directory
/// `cwd` when an override gives it; so is the `source` of a reference that an override gives.
///
/// # Errors
/// [`OpError::Coded`] when a value cannot be written as a setting, when the file or an override
/// names a path no setting has or a retired setting of the treatment, or when `env` is named
/// outside the `[env]` table. A failure to serialise names the caller's `verb`.
pub(crate) fn request_settings(
    verb: &'static str,
    file: &ExperimentFile,
    experiment_dir: &Path,
    fields: &[(FieldPath, String)],
    cwd: &Path,
) -> Result<ResolveInput, OpError> {
    check_env_source(
        file.fixed()
            .keys()
            .chain(file.factors().iter().map(|factor| &factor.path))
            .chain(fields.iter().map(|(path, _)| path)),
    )?;
    let mut values: BTreeMap<FieldPath, JsonValue> = file
        .fixed()
        .iter()
        .map(|(path, value)| (path.clone(), value.clone())) // BORROW: the input owns its paths and values
        .collect();
    if !file.env().is_empty() {
        values.insert(path_of(paths::ENV)?, json_of(verb, file.env())?);
    }
    values.insert(
        path_of(paths::REQUEST_HARNESS)?,
        json_of(verb, file.harness())?,
    );
    let file_values = FileValues::new(values.into_iter().collect())
        .relative_to(experiment_dir)
        .map_err(OpError::refused_by)?;
    let mut input = ResolveInput::new(file.secrets().iter().map(ToString::to_string).collect())
        .file(file_values);
    check_file_paths(file).map_err(OpError::refused_by)?;
    check_set_paths(fields)?;
    for (path, text) in fields {
        let mut value = value_of(text)?;
        if takes_reference(path) {
            // BORROW: .clone() gives the file values their own path
            let given = FileValues::new(vec![(path.clone(), value.clone())])
                .relative_to(cwd)
                .map_err(OpError::refused_by)?;
            if let Some((_, resolved)) = given.values.into_iter().next() {
                value = resolved;
            }
        }
        input = input.explicit(path.clone(), value); // BORROW: the input owns its path
    }
    Ok(input)
}

/// The name of the harness the request asks for: the experiment file's, as an override of
/// `request.harness` replaces it (an object with a `name`, or the name itself).
///
/// # Errors
/// [`OpError::Refused`] when the request names no harness or a name that is not text.
pub(crate) fn requested_harness(input: &ResolveInput) -> Result<String, OpError> {
    let whole = path_of(paths::REQUEST_HARNESS)?;
    let from_value = |value: &JsonValue| match value.as_value() {
        serde_json::Value::String(name) => Some(name.clone()), // BORROW: the caller owns the name
        serde_json::Value::Object(map) => map
            .get("name")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned), // BORROW: the caller owns the name
        serde_json::Value::Null
        | serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::Array(_) => None,
    };
    let mut name = input
        .file
        .as_ref()
        .and_then(|file| file.values.iter().rev().find(|(path, _)| *path == whole))
        .and_then(|(_, value)| from_value(value));
    for (path, value) in &input.explicit {
        if *path == whole {
            name = from_value(value);
        }
    }
    name.ok_or_else(|| OpError::refused("`request.harness` names no harness"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use candler_schemas::execution::ExperimentFile;
    use candler_schemas::primitives::FieldPath;
    use candler_schemas::values::JsonValue;

    use super::{ExperimentRequest, request_settings};
    use crate::ops::error::OpError;
    use crate::resolve::layers::ResolveInput;

    fn file(fixed: &str) -> ExperimentFile {
        let text = format!(
            "schema = \"experiment/1\"\nreplicates = 3\n{fixed}\n[budget.per_run]\nwall_s = 5\n\n[harness]\nname = \"h\"\n"
        );
        ExperimentFile::from_toml_str(&text).expect("an experiment file")
    }

    fn settings(file: &ExperimentFile, set: &[&str]) -> Result<ResolveInput, OpError> {
        let fields: Vec<(FieldPath, String)> = set
            .iter()
            .map(|text| {
                let (path, value) = text.split_once('=').expect("key=value");
                (path.parse().expect("a field path"), value.to_owned())
            })
            .collect();
        request_settings(
            "resolve",
            file,
            Path::new("/work"),
            &fields,
            Path::new("/work"),
        )
    }

    /// Guards: an experiment file without an `env` table gives the resolution no `env` value, so
    /// it resolves, and hashes, as before; a file with one gives exactly one `env` value, the
    /// table as written.
    /// Oracle: the paths and the table are written by hand.
    /// Bite: an empty `env` value written for a file that has no table.
    #[test]
    fn env_is_a_value_only_when_the_file_has_a_table() {
        let paths_of = |input: &ResolveInput| -> Vec<String> {
            input
                .file
                .iter()
                .flat_map(|values| values.values.iter())
                .map(|(path, _)| path.to_string())
                .collect()
        };
        let plain = settings(&file(""), &[]).expect("an input");
        assert!(!paths_of(&plain).iter().any(|path| path == "env"));
        let with = settings(&file("[env]\nTOOL_MODE = \"fast\"\n"), &[]).expect("an input");
        assert_eq!(
            paths_of(&with).iter().filter(|path| *path == "env").count(),
            1
        );
        let table = with
            .file
            .iter()
            .flat_map(|values| values.values.iter())
            .find(|(path, _)| path.as_str() == "env")
            .map(|(_, value)| value.as_value().clone());
        assert_eq!(table, Some(serde_json::json!({"TOOL_MODE": "fast"})));
    }

    /// Guards: the `[env]` table is the only source of `env`: a `[fixed]` key, a factor and a
    /// `--set` that name the path `env` are each refused, and the refusal names `env`.
    /// Oracle: the three spellings are written by hand; the word `env` is the key's own path.
    /// Bite: dropping any one of the three checks, which lets that channel write the table.
    #[test]
    fn env_has_one_source() {
        let fixed = file("[fixed]\nenv = \"x\"\n");
        let factor = file("[[factors]]\npath = \"env\"\nlevels = [\"a\", \"b\"]\n");
        let plain = file("");
        let cases = [
            ("fixed", settings(&fixed, &[])),
            ("factor", settings(&factor, &[])),
            ("set", settings(&plain, &["env=x"])),
            (
                "dotted",
                settings(
                    &file(
                        "[fixed.env]
x = \"y\"
",
                    ),
                    &[],
                ),
            ),
        ];
        for (channel, outcome) in cases {
            let error = outcome.expect_err(channel);
            assert!(
                error.to_string().contains("outside the `[env]` table"),
                "{channel}: {error}"
            );
        }
    }

    /// Guards: a reference that `--set` gives is read against the working directory, as the one
    /// `source` of a `[fixed]` reference is read against the file's directory: the two spellings
    /// of one directory reach the resolver as one absolute source, so they give one pin.
    /// Oracle: the working directory is `/work` and the file's directory is `/work/study`; the
    /// directory is written by hand as `shared` from the first and `../shared` from the second.
    /// Bite: leave the `--set` value as written, and its source stays `shared`.
    #[test]
    fn a_set_reference_and_a_file_reference_read_one_directory() {
        let fixed = file("[fixed]\n\"skills.demo\" = {source = \"../shared\"}\n");
        let fields = vec![(
            "skills.demo".parse().expect("a field path"),
            "{\"source\": \"shared\"}".to_owned(),
        )];
        let input = request_settings(
            "resolve",
            &fixed,
            Path::new("/work/study"),
            &fields,
            Path::new("/work"),
        )
        .expect("an input");
        let source_of = |values: &[(FieldPath, JsonValue)]| {
            values
                .iter()
                .find(|(path, _)| path.as_str() == "skills.demo")
                .map(|(_, value)| value.as_value()["source"].clone())
        };
        let from_file = input
            .file
            .iter()
            .flat_map(|file| file.values.iter())
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            source_of(&from_file),
            Some(serde_json::json!("/work/shared"))
        );
        assert_eq!(
            source_of(&input.explicit),
            Some(serde_json::json!("/work/shared"))
        );
    }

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
