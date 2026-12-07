#![cfg(test)]
//! The tagged enums of the wire are read from objects and from nothing else.

use std::str::FromStr;

use candler_schemas::evaluation::PluginManifest;
use candler_schemas::primitives::NameToken;
use candler_schemas::process::{ExitStatus, ProcessStart};
use candler_schemas::refusal::Refusal;
use candler_schemas::values::ValueSource;
use serde::de::DeserializeOwned;

fn read<T: DeserializeOwned>(text: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(text)
}

/// Guards: I12, I15 — a value source, a process start time and an exit status are written as
/// objects, so a list that happens to start with a kind name does not read as a record of that
/// kind. Oracle: the hand-written list and object texts below, each object being the positive
/// control of its list.
#[test]
fn tagged_enums_refuse_the_list_form_and_accept_the_object_form() {
    assert_eq!(
        read::<ExitStatus>(r#"{"kind":"code","code":3}"#).expect("object form"),
        ExitStatus::Code { code: 3 }
    );
    assert!(
        read::<ExitStatus>(r#"["code",3]"#).is_err(),
        "exit status as a list"
    );
    assert!(
        read::<ExitStatus>(r#"["signal",9]"#).is_err(),
        "signal as a list"
    );

    assert_eq!(
        read::<ProcessStart>(r#"{"kind":"unavailable"}"#).expect("object form"),
        ProcessStart::Unavailable
    );
    assert!(
        read::<ProcessStart>(r#"["unavailable"]"#).is_err(),
        "unavailable start as a list"
    );
    assert!(
        read::<ProcessStart>(r#"["darwin",1,2]"#).is_err(),
        "darwin start as a list"
    );
    assert!(
        read::<ProcessStart>(r#"["linux","3f2a9c1e-5b7d-4e08-9a6c-0123456789ab",7]"#).is_err(),
        "linux start as a list"
    );

    assert_eq!(
        read::<ValueSource>(r#"{"kind":"core_default"}"#).expect("object form"),
        ValueSource::CoreDefault
    );
    assert!(
        read::<ValueSource>(r#"["core_default"]"#).is_err(),
        "core default as a list"
    );
    assert!(
        read::<ValueSource>(r#"["derived","probe@1"]"#).is_err(),
        "derived source as a list"
    );
}

/// Guards: Run manifest — a derived source may record the location its step read; without one it writes no `from`, and an explicit `null` is refused. Oracle: the three wire texts written by hand.
#[test]
fn derived_source_carries_an_optional_location() {
    let step = || NameToken::from_str("probe@1").expect("a step");
    let with = read::<ValueSource>(r#"{"kind":"derived","step":"probe@1","from":"../skills"}"#)
        .expect("a derived source with a location");
    assert_eq!(
        with,
        ValueSource::derived_from(step(), "../skills".to_owned())
    );
    assert_eq!(
        serde_json::to_string(&with).expect("JSON"),
        r#"{"kind":"derived","step":"probe@1","from":"../skills"}"#
    );
    let without = ValueSource::derived(step());
    assert_eq!(
        serde_json::to_string(&without).expect("JSON"),
        r#"{"kind":"derived","step":"probe@1"}"#
    );
    assert!(
        read::<ValueSource>(r#"{"kind":"derived","step":"probe@1","from":null}"#).is_err(),
        "a null location"
    );
}

/// The manifest fields after the `schema` line: a valid evaluator-only manifest.
const MANIFEST_BODY: &str = r#"name = "rubric"
version = "0.4.2"
command = ["python", "run.py"]
protocol = { major = 1, minor = 0 }
environment = { kind = "none" }
"#;

/// The version of the manifest that declared agent environments.
const PREVIOUS_VERSION: u32 = 1;

/// The table the previous manifest version declared and this one no longer knows.
const AGENT_ENVIRONMENT: &str = "\n[agent_environments.web]\nvalues = {}\ninputs = []\n";

/// A manifest of the given `schema` version, with `tail` appended.
fn manifest_text(schema: &str, tail: &str) -> String {
    format!("schema = \"{schema}\"\n{MANIFEST_BODY}{tail}")
}

/// Guards: R01 §Rulings 1 — a manifest at any version but `plugin-manifest/2` is refused for its version, at `/schema`, with a message that names `plugin-manifest/2`; a `/1` manifest that still holds `[agent_environments]` meets the version first, not the unknown field. Oracle: the manifest texts written by hand.
/// Bite: the version read after the fields (the unknown field wins), or `PLUGIN_MANIFEST_SCHEMA` left at `/1`.
#[test]
fn a_manifest_of_another_version_is_refused_for_its_version_first() {
    let previous = format!("plugin-manifest/{PREVIOUS_VERSION}");
    for (name, schema, tail) in [
        ("a previous manifest", previous.as_str(), ""),
        (
            "a previous manifest with the removed table",
            previous.as_str(),
            AGENT_ENVIRONMENT,
        ),
        (
            "a later manifest with the removed table",
            "plugin-manifest/3",
            AGENT_ENVIRONMENT,
        ),
    ] {
        let error =
            PluginManifest::from_toml_str(manifest_text(schema, tail).as_str()).expect_err(name);
        assert_eq!(error.code().as_str(), "plugin.manifest_invalid", "{name}");
        assert_eq!(error.path().as_deref(), Some("/schema"), "{name}");
        assert!(
            error.to_string().contains("plugin-manifest/2"),
            "{name}: the message names the version it reads: {error}"
        );
    }
    PluginManifest::from_toml_str(manifest_text("plugin-manifest/2", "").as_str())
        .expect("a /2 manifest reads");
}

/// Guards: R01 §Inventory — a manifest declares an evaluator only: `[agent_environments]` is an unknown field of a `/2` manifest. Oracle: the table written by hand.
/// Bite: the field restored on the manifest, or the unknown-field refusal widened to another code.
#[test]
fn a_manifest_declares_no_agent_environment() {
    let error = PluginManifest::from_toml_str(
        manifest_text("plugin-manifest/2", AGENT_ENVIRONMENT).as_str(),
    )
    .expect_err("agent_environments is removed");
    assert_eq!(error.code().as_str(), "plugin.unknown_field");
    assert_eq!(error.path().as_deref(), Some("/agent_environments"));
}
