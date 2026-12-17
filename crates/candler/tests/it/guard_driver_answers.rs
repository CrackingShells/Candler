//! Guards: every agent setting is reached by a configuration path or is listed in `NO_PATH` with
//! where it comes from, `NO_PATH` lists nothing a path reaches, and every driver answers every
//! setting a path reaches with words.

use std::mem::discriminant;

use candler_core::resolve::paths::{CONFIGURATION_PATHS, NO_PATH, Reach};
use candler_harness::agent_config::instructions;
use candler_harness::driver::DriverError;
use candler_harness::spec::{AgentSetting, Cell};
use candler_schemas::primitives::FieldPath;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::json;

use crate::drivers::Registry;

fn reached(setting: AgentSetting) -> bool {
    CONFIGURATION_PATHS.iter().any(|row| match row.reach {
        Reach::Agent(keys) => keys
            .iter()
            .any(|key| discriminant(key) == discriminant(&setting)),
        Reach::CandlerOnly => false,
    })
}

#[test]
fn every_agent_setting_is_reached_by_a_path_or_has_no_path() {
    let stray: Vec<AgentSetting> = AgentSetting::ALL
        .into_iter()
        .filter(|setting| {
            !reached(*setting)
                && !NO_PATH
                    .iter()
                    .any(|(listed, _)| discriminant(listed) == discriminant(setting))
        })
        .collect();
    assert!(stray.is_empty(), "reached by no path: {stray:?}");
    let stale: Vec<AgentSetting> = NO_PATH
        .iter()
        .map(|(listed, _)| *listed)
        .filter(|listed| reached(*listed))
        .collect();
    assert!(stale.is_empty(), "listed in NO_PATH and reached: {stale:?}");
}

#[test]
fn every_driver_answers_every_path_that_reaches_the_agent() {
    let registry = Registry::builtin();
    for name in registry.names() {
        let Ok(driver) = registry.driver(&name) else {
            panic!("{name} is registered");
        };
        for row in &CONFIGURATION_PATHS {
            let Reach::Agent(keys) = row.reach else {
                continue;
            };
            for key in keys {
                assert!(
                    !driver.answer(*key).text().is_empty(),
                    "{name}: {} has no answer for {key:?}",
                    row.path
                );
            }
        }
    }
}

/// Guards: the harnesses the binary registers are the harnesses that the keys below a cell's
/// `instructions.global` are checked against: each registered name is accepted as a key, and the
/// refusal of a key that names none lists exactly the registered names.
/// Oracle: the registry builds its names from its drivers; the list in the refusal is the one the
/// check of `candler_harness::agent_config::instructions` reads from `candler-harness`.
/// Bite: register a driver the list does not name, or list an id no driver has.
#[test]
fn the_registered_harnesses_are_the_listed_ones() {
    let mut registered = Registry::builtin().names();
    registered.sort();
    let table = |key: &str| {
        vec![ResolvedValue::recorded(
            format!("instructions.global.{key}")
                .parse::<FieldPath>()
                .expect("a field path"),
            JsonValue::new(json!("text")).expect("a JSON value"),
        )]
    };
    for name in &registered {
        let values = table(name);
        let read = instructions(&Cell::new(&values), name);
        assert!(
            matches!(read, Ok(Some(_))),
            "{name} is registered and must be accepted as a key: {read:?}"
        );
    }
    let values = table("nonesuch");
    let Err(DriverError::InvalidValue { detail, .. }) =
        instructions(&Cell::new(&values), "claude-code")
    else {
        panic!("a key that names no harness is refused");
    };
    let (_, list) = detail
        .split_once("the registered ones are ")
        .expect("the refusal lists the registered harnesses");
    let mut listed: Vec<String> = list.split(", ").map(str::to_owned).collect();
    listed.sort();
    assert_eq!(registered, listed);
}
