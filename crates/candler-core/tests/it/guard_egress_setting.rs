#![cfg(test)]
//! Guards for the egress allowlist `isolation.egress`: the parse table, the refusals at resolve
//! and per cell, and the cell it makes.
//!
//! The expected values are the hostname rule of RFC 1123 §2.1 worked by hand, literals, and the
//! digest of a cell with no egress value, pinned as a literal.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use candler_core::isolation::gateway::render_egress;
use candler_core::jobs::model::JobSpec;
use candler_core::jobs::orchestrate::session::cells_of;
use candler_core::resolve::config::{Config, UserConfig};
use candler_core::resolve::layers::{FileValues, Resolution, ResolveInput};
use candler_core::resolve::preflight::ResolveError;
use candler_core::resolve::steps::egress::{EgressRefusal, HostPort};
use candler_core::resolve::steps::ground_truth::GroundTruth;
use candler_core::runner::plan::{Force, PlanCtx, PlanError, PlanMode, plan_runs};
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_schemas::execution::ExperimentFile;
use candler_schemas::execution::paths;
use candler_schemas::primitives::FieldPath;
use candler_schemas::refusal::Refusal;
use candler_schemas::values::{JsonValue, ResolvedValue, ValueSource};
use serde_json::{Value, json};

use crate::support;

fn fp(text: &str) -> FieldPath {
    text.parse().expect("a field path")
}

fn js(value: Value) -> JsonValue {
    JsonValue::new(value).expect("a JSON value")
}

async fn resolve(fixed: &[(&str, Value)]) -> Result<Resolution, ResolveError> {
    let cwd = Path::new("/work");
    let config = Arc::new(Config::new(
        cwd.to_owned(),
        None,
        UserConfig::default(),
        Some(cwd.join("state")),
    ));
    // the other steps of the registration need the harness the cell runs
    let values = fixed
        .iter()
        .map(|(path, value)| (fp(path), js(value.clone())))
        .chain([(fp("request.harness"), js(json!({"name": "claude-code"})))])
        .collect();
    support::pins::production(
        config,
        &support::pins::fresh_pins(),
        Arc::new(support::pins::StubImages),
        GroundTruth::default(),
        false,
    )
    .resolve(ResolveInput::new(Vec::new()).file(FileValues::new(values)))
    .await
}

/// Guards: R06 D3 — a wrong allowlist is refused when the experiment resolves, before any job
/// starts, with the code of the refusal and the entry in the message; a well-formed list
/// resolves, held as written (canonical form is the cell's, at planning); the step derives
/// nothing, so an empty or absent value resolves as written.
/// Oracle: the codes of D3, and the written value read back unchanged.
/// Bite: the step left unregistered or its refusal routed as `resolve.preflight_failed`; a
/// refusal of every list re-inserted (the well-formed list is refused).
#[tokio::test]
async fn egress_checked_at_resolve() {
    match resolve(&[(
        paths::ISOLATION_EGRESS,
        json!(["pypi.org:443", "10.0.0.1:80"]),
    )])
    .await
    {
        Err(ResolveError::Egress(refusal @ EgressRefusal::Invalid { .. })) => {
            assert_eq!(Refusal::code(&refusal).as_str(), "isolation.egress_invalid");
            assert!(refusal.to_string().contains("10.0.0.1:80"), "{}", refusal);
        }
        other => panic!("an IP literal: {:?}", other.map(|_| ())),
    }
    match resolve(&[
        (paths::ISOLATION_EGRESS, json!(["pypi.org:443"])),
        (paths::ISOLATION_NETWORK, json!("bridge")),
    ])
    .await
    {
        Err(ResolveError::Egress(refusal @ EgressRefusal::WithBridge { .. })) => {
            assert_eq!(
                Refusal::code(&refusal).as_str(),
                "isolation.egress_with_bridge"
            );
            assert!(refusal.to_string().contains("pypi.org:443"), "{}", refusal);
        }
        other => panic!("bridge: {:?}", other.map(|_| ())),
    }
    let written = json!(["PyPI.org:443"]);
    let resolution = resolve(&[(paths::ISOLATION_EGRESS, written.clone())])
        .await
        .expect("a well-formed list resolves");
    let held = resolution
        .values
        .iter()
        .find(|value| value.path().as_str() == paths::ISOLATION_EGRESS)
        .and_then(ResolvedValue::value)
        .map(|value| value.as_value().clone());
    assert_eq!(
        held,
        Some(written),
        "the step settles it and derives nothing"
    );
    let written = json!([]);
    let resolution = resolve(&[(paths::ISOLATION_EGRESS, written.clone())])
        .await
        .expect("an empty list resolves");
    let held = resolution
        .values
        .iter()
        .find(|value| value.path().as_str() == paths::ISOLATION_EGRESS)
        .and_then(ResolvedValue::value)
        .map(|value| value.as_value().clone());
    assert_eq!(held, Some(written), "the step derives nothing");
    assert!(
        resolution
            .sources
            .iter()
            .filter(|entry| entry.path().as_str() == paths::ISOLATION_EGRESS)
            .all(|entry| !matches!(entry.source(), ValueSource::Derived { .. })),
        "no derived source"
    );
    assert!(resolve(&[]).await.is_ok(), "an absent value resolves");
}

fn experiment_with(factors: &str) -> ExperimentFile {
    let text = format!(
        "schema = \"experiment/1\"\nreplicates = 1\n\n{factors}\n[budget.per_run]\nwall_s = 60\n\n\
         [harness]\nname = \"claude-code\"\n"
    );
    ExperimentFile::from_toml_str(&text).expect("an experiment")
}

/// Plans `file` over `fixed` and returns, per cell, its digest and values.
async fn planned(
    file: &ExperimentFile,
    fixed: &[(&str, Value)],
) -> Result<Vec<(String, Vec<(String, Value)>)>, PlanError> {
    let mut all = vec![(
        "harness",
        json!({"name": "claude-code", "version": "2.1.311"}),
    )];
    all.extend(fixed.iter().map(|(path, value)| (*path, value.clone())));
    let mut resolution = resolve(&all).await.expect("the fixed values resolve");
    // the cell is the written values and the egress step's: what the other steps derive is theirs
    let written = |path: &FieldPath| all.iter().any(|(at, _)| fp(at) == *path);
    resolution.values.retain(|value| written(value.path()));
    resolution.settings.retain(|value| written(value.path()));
    resolution.sources.retain(|entry| written(entry.path()));
    let (dir, store, lock) = support::run_plan::fresh_store();
    let ctx = PlanCtx {
        store,
        experiment_lock: lock,
        secrets_present: BTreeSet::new(),
        input_targets: Vec::new(),
        driver: Some(Arc::new(ClaudeCodeDriver::new())),
    };
    let outcome = plan_runs(&ctx, file, &resolution, Force::No, PlanMode::Check)?;
    let spec = JobSpec {
        experiment: file.clone(),
        resolutions: vec![candler_core::runner::references::Resolved {
            tuple: Vec::new(),
            resolution,
        }],
        plans: outcome.plans.clone(),
        budget: file.budget().clone(),
        force: false,
        inputs: Vec::new(),
        evaluation_inputs: Vec::new(),
    };
    let cells = cells_of(&spec, &outcome, &BTreeSet::new(), &BTreeMap::new());
    drop(dir);
    Ok(cells
        .iter()
        .map(|(digest, cell)| {
            let values = cell
                .comparable
                .values()
                .iter()
                .filter_map(|value| {
                    Some((value.path().to_string(), value.value()?.as_value().clone()))
                })
                .collect();
            (digest.to_string(), values)
        })
        .collect())
}

fn egress_of(values: &[(String, Value)]) -> Option<Value> {
    values
        .iter()
        .find(|(path, _)| path == paths::ISOLATION_EGRESS)
        .map(|(_, value)| value.clone())
}

/// The digest of the cell whose egress is `["a.org:443", "pypi.org:443"]`.
const LISTED_DIGEST: &str =
    "sha256:a5a565437fc1c5df2b7bf86b7cf0adbdcc728704ce2c212ff592b92e6aa4c715";

/// The digest of the cell of the plain experiment (no egress value).
const BASE_DIGEST: &str = "sha256:a65af515938c3ef74e51fa62aa8d448120b9ef29ce57ab943167cc95e19f1aa6";

/// Guards: R06 D3 — a cell with no egress value keeps its digest, and an empty list is an absent
/// value (no allowlist, no proxy), so it digests as one.
/// Oracle: the digest of the cell's body, worked out by an independent RFC 8785 script and pinned
/// as a literal; it is the digest the cell had before the record left the body, with its
/// `treatment` key deleted.
/// Bite: the empty list kept as `Some([])` (it digests apart from absent); a value written into
/// every cell (the plain digest moves).
#[tokio::test]
async fn egress_unset_leaves_the_cell() {
    let file = experiment_with("");
    let plain = planned(&file, &[]).await.expect("plans");
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].0, BASE_DIGEST, "an absent value moves no digest");
    assert_eq!(egress_of(&plain[0].1), None);

    let empty = planned(&file, &[(paths::ISOLATION_EGRESS, json!([]))])
        .await
        .expect("plans");
    assert_eq!(
        empty, plain,
        "an empty list is an absent value, digest and values"
    );
}

/// Guards: R06 D3 — a cell whose effective values pair an allowlist with `bridge` is refused when
/// the cells are planned, with `isolation.egress_with_bridge`, even when only a factor level sets
/// the list; a factor level with a bad entry is `isolation.egress_invalid`; a well-formed list a
/// factor level sets is accepted and parses, canonicalises and digests as a cell value.
/// Oracle: the codes of D3; the canonical lists written by hand; the digest of the canonical list
/// pinned as a literal; the fixed `bridge` resolves alone because no list is written there.
/// Bite: the per-cell call dropped from the plan (the cell plans with both); entries left unsorted
/// (the unsorted and the sorted spelling digest apart).
#[tokio::test]
async fn egress_checked_per_cell() {
    let factor = |level: &str| {
        experiment_with(&format!(
            "[[factors]]\npath = \"isolation.egress\"\nlevels = [{level}]\n"
        ))
    };
    for (name, level, code) in [
        (
            "a list with bridge",
            "[\"pypi.org:443\"]",
            "isolation.egress_with_bridge",
        ),
        ("a bad entry", "[\"pypi.org\"]", "isolation.egress_invalid"),
    ] {
        match planned(
            &factor(level),
            &[(paths::ISOLATION_NETWORK, json!("bridge"))],
        )
        .await
        {
            Err(PlanError::Egress(refusal)) => {
                assert_eq!(Refusal::code(&refusal).as_str(), code, "{name}");
            }
            other => panic!("{name}: {:?}", other.map(|cells| cells.len())),
        }
    }
    assert!(
        planned(
            &factor("[]"),
            &[(paths::ISOLATION_NETWORK, json!("bridge"))]
        )
        .await
        .is_ok(),
        "an empty list with bridge plans"
    );
    // A well-formed list a factor level sets plans, as the canonical list: lowercase, sorted, no
    // repeats. Unsorted or repeated entries must not change the digest.
    let unsorted = planned(
        &factor("[\"PyPI.org:443\", \"a.org:443\", \"pypi.org:443\"]"),
        &[],
    )
    .await
    .expect("a well-formed list plans");
    assert_eq!(unsorted.len(), 1);
    assert_eq!(
        egress_of(&unsorted[0].1),
        Some(json!(["a.org:443", "pypi.org:443"])),
        "the cell holds the canonical list"
    );
    let sorted = planned(&factor("[\"a.org:443\", \"pypi.org:443\"]"), &[])
        .await
        .expect("plans");
    assert_eq!(unsorted[0].0, sorted[0].0, "the same list is the same cell");
    assert_eq!(sorted[0].0, LISTED_DIGEST);
    assert_ne!(LISTED_DIGEST, BASE_DIGEST, "a list moves the digest");
    let other = planned(&factor("[\"a.org:443\", \"b.org:443\"]"), &[])
        .await
        .expect("plans");
    assert_ne!(other[0].0, sorted[0].0, "another list is another cell");
}

/// The parsed allowlist of `entries`.
fn allowlist(entries: &[&str]) -> Vec<HostPort> {
    support::pins::hostports(entries)
}

/// Guards: D2 — one host on a port gets everything, plain or with its own SNI.
/// Oracle: the rule, written by hand.
/// Bite: the proxy's server block rendered without `ssl_preread` or with the wrong upstream.
#[test]
fn plan_render_one_host_per_port() {
    let expected = "  map $ssl_preread_server_name $egress_up_443 {\n    hostnames;\n    default \"\";\n    \"\" a.test:443;\n    a.test a.test:443;\n  }\n  server {\n    listen 443;\n    ssl_preread on;\n    proxy_pass $egress_up_443;\n    proxy_connect_timeout 10s;\n    js_filter egress.guard;\n  }\n";
    assert_eq!(render_egress(&allowlist(&["a.test:443"])), expected);
}

/// Guards: D2 — hosts sharing a port need a matching SNI; a plain connection is closed.
/// Oracle: the rule, written by hand.
/// Bite: the plain-connection row rendered for a port that several hosts share.
#[test]
fn plan_render_shared_port_needs_sni() {
    let out = render_egress(&allowlist(&["a.test:443", "b.test:443", "c.test:8443"]));
    assert!(out.contains(
        "$egress_up_443 {\n    hostnames;\n    default \"\";\n    a.test a.test:443;\n    b.test b.test:443;\n  }"
    ));
    assert!(!out.contains("\"\" a.test:443"));
    assert!(out.contains("\"\" c.test:8443;"));
    assert!(out.contains("listen 8443;"));
}
