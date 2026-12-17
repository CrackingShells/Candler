//! Guards for the layering of values: the order of the six layers.

use std::path::Path;

use candler_schemas::primitives::{FieldPath, NameToken};
use candler_schemas::values::{JsonValue, ResolvedValue, SourceEntry, ValueSource};
use serde_json::json;

use super::{Layered, ResolveInput};
use crate::resolve::config::{Config, UserConfig};

fn fp(text: &str) -> FieldPath {
    text.parse().expect("a field path")
}

fn nt(text: &str) -> NameToken {
    text.parse().expect("a name@token")
}

fn js(text: &str) -> JsonValue {
    JsonValue::new(json!(text)).expect("a JSON value")
}

fn text_of(value: &ResolvedValue) -> Option<&str> {
    // BORROW: `.as_str()` views the JSON string as a `&str`
    value.value().and_then(|v| v.as_value().as_str())
}

/// A config with no project whose user state lives in `<cwd>/state`.
fn empty_config(cwd: &Path) -> Config {
    Config::new(
        // BORROW: `.to_owned()` makes the owned path the config holds
        cwd.to_owned(),
        None,
        UserConfig::default(),
        Some(cwd.join("state")),
    )
}

/// Guards: I12 — the six layers of R01's resolution order: for a path set at levels k..6 only
/// (explicit argument, experiment or suite file, project config, user config, derived value, core
/// default), level k wins and names its source; the sources cover exactly the values and settings,
/// and the store root and an explicit path are settings. Oracle: R01 §Operation API, resolution
/// order and value sources, written out as the table below.
#[test]
fn the_highest_layer_that_sets_a_path_wins_and_names_its_source() {
    let root = tempfile::tempdir().expect("a temp dir");
    let cwd = root.path();
    let config = empty_config(cwd);
    let seed = fp("run.seed");
    let step = nt("probe@1");
    let table: [(&str, ValueSource); 6] = [
        ("v1", ValueSource::ExplicitArgument),
        ("v2", ValueSource::ExperimentFile),
        ("v3", ValueSource::ProjectConfig),
        ("v4", ValueSource::UserConfig),
        // BORROW: `.clone()` makes the owned step the source holds
        ("v5", ValueSource::derived(step.clone())),
        ("v6", ValueSource::CoreDefault),
    ];
    for (row, (winner, source)) in table.iter().enumerate() {
        let level = row + 1;
        let input = ResolveInput::new(Vec::new())
            .explicit_path(&config, fp("run.input_dir"), Path::new("in/file"))
            .expect("a UTF-8 path");
        let mut layered = Layered::new(&config, input).expect("layers");
        let at = |n: usize| (level <= n).then(|| (seed.clone(), js(&format!("v{n}")))); // BORROW: owned path for the layer entry
        layered.explicit.extend(at(1));
        layered.file.extend(at(2));
        layered.project.extend(at(3));
        layered.user.extend(at(4));
        // BORROW: `.clone()` makes the owned entries the layer holds
        layered
            .derived
            // BORROW: each derived entry owns a copy of the step name
            .extend(at(5).map(|(path, value)| (step.clone(), path, value)));
        layered.core_defaults.extend(at(6));

        let resolution = layered.resolve();
        let values: Vec<&FieldPath> = resolution.values.iter().map(ResolvedValue::path).collect();
        assert_eq!(values, vec![&seed], "row {level}: values");
        let settings: Vec<&FieldPath> = resolution
            .settings
            .iter()
            .map(ResolvedValue::path)
            .collect();
        let (input_dir, store_root) = (fp("run.input_dir"), fp("store.root"));
        assert_eq!(settings, vec![&input_dir, &store_root], "row {level}");
        let sources: Vec<&FieldPath> = resolution.sources.iter().map(SourceEntry::path).collect();
        assert_eq!(
            sources,
            vec![&input_dir, &seed, &store_root],
            "row {level}: sources cover values and settings"
        );

        assert_eq!(
            resolution.values.first().and_then(text_of),
            Some(*winner),
            "row {level}: value"
        );
        let source_of = |path: &FieldPath| {
            resolution
                .sources
                .iter()
                .find(|entry| entry.path() == path)
                .map(SourceEntry::source)
        };
        assert_eq!(source_of(&seed), Some(source), "row {level}: source");
        assert_eq!(
            source_of(&input_dir),
            Some(&ValueSource::ExplicitArgument),
            "row {level}"
        );
        assert_eq!(
            source_of(&store_root),
            Some(&ValueSource::CoreDefault),
            "row {level}"
        );
        let cwd_text = cwd.display();
        assert_eq!(
            resolution.settings.first().and_then(text_of),
            // BORROW: `.as_str()` views the expected text as a `&str`
            Some(format!("{cwd_text}/in/file").as_str())
        );
        assert_eq!(
            resolution.settings.get(1).and_then(text_of),
            // BORROW: `.as_str()` views the expected text as a `&str`
            Some(format!("{cwd_text}/state/candler/store").as_str())
        );
    }
}
