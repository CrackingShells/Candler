//! `candler run` starts a detached supervisor and returns; nothing marked outlives the job.
#![cfg(test)]
use candler_test_std::lock::is_held;
use candler_test_std::wait::{poll, until};

use crate::support::cli_run;

use std::fs;
use std::time::Duration;

use candler_core::jobs::dir::JobDir;
use candler_core::store::layout::StoreLayout;
use candler_schemas::listing::JobStarted;
use candler_schemas::primitives::JobId;
use candler_test_core::fixtures::start::is_recorded_start;
use candler_test_std::start::of;

use cli_run::{World, world};

/// The word of a docker call that removes a container, built from parts.
fn remove_verb() -> String {
    ["r", "m"].concat()
}

/// Guards: I15, I16 — run returns at once, the supervisor outlives it holding the job lock, and
/// after job.ended nothing marked or unmatched remains.
///
/// Oracle: the OS; the PATH-fake docker log.
///
/// Bite: wait on the supervisor in the launcher (no detach).
#[test]
fn b35_run_returns_supervisor_outlives() {
    let world = world();
    let out = world.launch();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "the launcher exits 0: {:?}\nstdout: {stdout}\nstderr: {stderr}\ncalls:\n{}",
        out.status,
        world.calls()
    );
    let id = serde_json::from_slice::<JobStarted>(&out.stdout)
        .unwrap()
        .job;
    let layout = StoreLayout::new(&world.store());
    let dir = JobDir::open(&layout, &id).unwrap();

    // The launcher has exited, and the supervisor named in job.json is alive, with its start.
    let record = dir.record().unwrap();
    let supervisor = record.supervisor();
    assert_ne!(supervisor.pid(), std::process::id());
    assert!(
        is_recorded_start(&of(supervisor.pid()), supervisor.start()),
        "the supervisor named in job.json is alive with the recorded start time"
    );
    // A test-side try of the job lock reads held: the supervisor holds it.
    assert!(
        is_held(dir.path()),
        "the supervisor holds the job lock after the launcher has gone"
    );

    // The job ends, and the lock is released last.
    let events = dir.path().join("events.jsonl");
    let ended = poll(Duration::from_secs(90), || {
        fs::read_to_string(&events).is_ok_and(|text| text.contains("job.ended"))
            && !is_held(dir.path())
    });
    assert!(
        ended,
        "job.ended appears and the lock is released\ncalls:\n{}\nsupervisor.log:\n{}",
        world.calls(),
        fs::read_to_string(dir.path().join("supervisor.log")).unwrap_or_default()
    );

    // No process carries a marker of this job's: the gateway, a reference pin, a control
    // container of the supervisor, or a run key the fake saw.
    let calls = world.calls();
    let mut markers = vec![
        format!("CANDLER_RUN=gateway-{}-", supervisor.pid()),
        format!("CANDLER_RUN=reference-pin-{}-", supervisor.pid()),
        format!("CANDLER_RUN=control-{}-", supervisor.pid()),
    ];
    for key in cli_run::run_keys(&calls) {
        markers.push(format!("CANDLER_RUN={key} "));
    }
    let listing = cli_run::ps_with_environment();
    for line in listing.lines() {
        for marker in &markers {
            assert!(
                !line.contains(marker.as_str()),
                "a process marked by the job remains: {line}"
            );
        }
    }

    // The job ran a cell to a sealed run.
    world.assert_sealed(1);

    // Every container the fake handed out has a removal in its log.
    let handed = world.handed_out();
    assert!(!handed.is_empty(), "the job created containers\n{calls}");
    let verb = remove_verb();
    for id in &handed {
        assert!(
            calls
                .lines()
                .any(|line| line.contains(&format!(" {verb} ")) && line.ends_with(id.as_str())),
            "container {id} has no removal in the log\n{calls}"
        );
    }
    world.remove();
}

/// Waits for the job `launch` printed to end and release its lock, and returns its id.
fn finish(world: &World, out: &std::process::Output) -> JobId {
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "the launcher exits 0: {:?}\nstdout: {stdout}\nstderr: {stderr}",
        out.status
    );
    let id = serde_json::from_slice::<JobStarted>(&out.stdout)
        .unwrap()
        .job;
    let dir = JobDir::open(&StoreLayout::new(&world.store()), &id).unwrap();
    let events = dir.path().join("events.jsonl");
    let ended = poll(Duration::from_secs(90), || {
        fs::read_to_string(&events).is_ok_and(|text| text.contains("job.ended"))
            && !is_held(dir.path())
    });
    assert!(ended, "the job ends\ncalls:\n{}", world.calls());
    world.assert_sealed(1);
    id
}

/// What the launcher said on its standard error.
fn stderr_of(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Guards: R01 §Experiment file — a relative `source` of a reference is read from the experiment
/// file's directory, whatever directory `candler run` is started in.
///
/// Oracle: hand-written: the skills repository sits beside the experiment file as `skills`, the
/// working directory holds no `skills`, and the launcher must exit 0.
///
/// Bite: join the source to the working directory instead of the experiment file's directory.
#[test]
fn a_reference_source_is_relative_to_the_experiment_file() {
    let world = world();
    world.set_source(Some("skills"));
    assert!(
        !world.work.join("skills").exists(),
        "the working directory holds no skills"
    );
    let out = world.launch();
    finish(&world, &out);
    world.remove();
}

/// Guards: R01 §Experiment file — a reference pinned to a tag that names no source is refused, and
/// the refusal names `skills.demo`.
///
/// Oracle: hand-written: the message must hold the path `skills.demo`, and no job starts.
///
/// Bite: drop the refusal of a tag with no source.
#[test]
fn a_reference_source_is_required_by_a_tag() {
    let world = world();
    world.set_source(None);
    let out = world.launch();
    let stderr = stderr_of(&out);
    assert!(!out.status.success(), "the launcher refuses\n{stderr}");
    assert!(
        stderr.contains("skills.demo"),
        "the refusal names the path\n{stderr}"
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        "no job id is printed"
    );
    world.remove();
}

/// Guards: R01 §Experiment file — the retired setting `request.treatment_source` is refused by
/// name, a relative value and an absolute one alike, before any job exists, and the refusal
/// points to the `source` of the reference at `skills.<name>`.
///
/// Oracle: hand-written: the message holds the setting's path and `skills.<name>`, no job
/// id is printed and the store holds no job.
///
/// Bite: drop the refusal of the setting in `request_settings`.
#[test]
fn treatment_source_setting_is_refused_by_name() {
    let world = world();
    let absolute = world.skills.display().to_string();
    for value in ["skills", absolute.as_str()] {
        let setting = format!("request.treatment_source={value}");
        let out = world.launch_with(&["--set", setting.as_str()]);
        let stderr = stderr_of(&out);
        assert!(
            !out.status.success(),
            "{value}: the launcher refuses\n{stderr}"
        );
        assert!(
            stderr.contains("request.treatment_source") && stderr.contains("skills.<name>"),
            "{value}: the refusal names the setting and its replacement\n{stderr}"
        );
        assert!(
            String::from_utf8_lossy(&out.stdout).trim().is_empty(),
            "{value}: no job id is printed"
        );
        let jobs = world.store().join("jobs");
        assert!(
            fs::read_dir(&jobs)
                .ok()
                .is_none_or(|mut found| found.next().is_none()),
            "{value}: no job directory exists"
        );
    }
    world.remove();
}

/// Guards: R01 §Experiment file — a source given by `--set` for a reference is read against the
/// current directory, as a command-line path is, and its `from` is an absolute path with no `.`
/// or `..` segment.
///
/// Oracle: hand-written: the skills repository is `../skills` from the working directory, and
/// the manifest's `from` must name that repository, canonically, without a relative segment.
///
/// Bite: leave the `--set` source unresolved.
#[test]
fn a_reference_source_given_by_set_is_relative_to_the_cwd() {
    let world = world();
    let skill = r#"skills.extra={"source":"../skills","tag":"v1","path":".claude/skills/demo"}"#;
    let out = world.launch_with(&["--set", skill]);
    finish(&world, &out);
    let layout = StoreLayout::new(&world.store());
    let mut froms = Vec::new();
    for text in manifests_under(&layout.runs_dir()) {
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        collect_from(&json, &mut froms);
    }
    assert!(!froms.is_empty(), "the manifest records a `from`");
    for from in froms {
        let path = std::path::Path::new(&from);
        assert!(path.is_absolute(), "`{from}` is absolute");
        assert!(
            path.components().all(|part| matches!(
                part,
                std::path::Component::RootDir | std::path::Component::Normal(_)
            )),
            "`{from}` holds no `.` or `..` segment"
        );
        assert_eq!(
            fs::canonicalize(path).unwrap(),
            fs::canonicalize(&world.skills).unwrap(),
            "`{from}` is the skills repository"
        );
    }
    world.remove();
}

/// Every string held under a key `from`, at any depth of `value`.
fn collect_from(value: &serde_json::Value, found: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                match (key.as_str(), inner) {
                    ("from", serde_json::Value::String(text)) => found.push(text.clone()),
                    _ => collect_from(inner, found),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| collect_from(item, found)),
        serde_json::Value::Null
        | serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::String(_) => {}
    }
}

/// Guards: I7, I12 — a tag moved in the checkout after a run is refused when the experiment is
/// run again, the refusal shows the commit the run pinned and the one the tag names now, and
/// `--force` runs anyway and records the deviation.
///
/// Oracle: `git rev-parse v1^{commit}` in the checkout before and after the move.
///
/// Bite: resolve the tag to the stored commit instead of reading it from the checkout again.
#[test]
fn a_moved_tag_of_the_skill_is_refused_on_resume() {
    let world = world();
    let out = world.launch();
    finish(&world, &out);

    let (before, after) = world.move_tag();
    assert_ne!(before, after, "the tag moved");
    let refused = world.launch();
    let stderr = stderr_of(&refused);
    assert!(!refused.status.success(), "the launcher refuses\n{stderr}");
    assert!(
        stderr.contains("skills.demo"),
        "the refusal names the reference\n{stderr}"
    );
    assert!(
        stderr.contains(&before) && stderr.contains(&after),
        "the refusal shows both commits ({before}, {after})\n{stderr}"
    );

    let forced = world.launch_with(&["--force"]);
    finish(&world, &forced);
    // The forced run is a second sealed run, so the manifest read below is a finished run's.
    world.assert_sealed(2);
    let layout = StoreLayout::new(&world.store());
    let manifests = manifests_under(&layout.runs_dir());
    assert!(
        manifests.iter().any(|text| text.contains("\"deviations\"")
            && text.contains(&before)
            && text.contains(&after)),
        "a forced run records the deviation"
    );
    world.remove();
}

/// The text of every `manifest.json` below `dir`.
fn manifests_under(dir: &std::path::Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(manifests_under(&path));
        } else if path.file_name().is_some_and(|name| name == "manifest.json") {
            found.extend(fs::read_to_string(&path));
        }
    }
    found
}

/// Runs `git` in `dir`, panicking when it fails.
fn run_git(dir: &std::path::Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.org")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.org")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// A second commit of the skills repository, tagged `v2`.
fn tag_second_commit(world: &World) {
    let skill = world.skills.join(".claude").join("skills").join("demo");
    fs::write(skill.join("SKILL.md"), "# second\n").unwrap();
    run_git(&world.skills, &["commit", "-q", "-a", "-m", "second"]);
    run_git(&world.skills, &["tag", "v2"]);
}

/// Guards: T3 through the binary -- an experiment whose `skills.demo` factor has two table
/// levels plans one cell per level: two sealed runs whose manifests hold two pins, and no level
/// is reported unresolved.
/// Oracle: the tags `v1` and `v2` written in the experiment, one on each of two commits of the
/// skills repository.
/// Bite: fold every cell to the first level, or leave a treatment table out of the level count.
#[test]
fn t3_cli_two_reference_levels_plan_two_cells() {
    let world = world();
    tag_second_commit(&world);
    let source = world.skills.display().to_string();
    world.declare_skill_levels(
        &format!(
            "[{{source = \"{source}\", path = \".claude/skills/demo\", tag = \"v1\"}}, {{source = \"{source}\", path = \".claude/skills/demo\", tag = \"v2\"}}]"
        ),
    );
    let out = world.launch();
    assert!(
        !stderr_of(&out).contains("has no resolution"),
        "no level is unresolved\n{}",
        stderr_of(&out)
    );
    finish(&world, &out);
    world.assert_sealed(2);
    let mut tags: Vec<String> = manifests_under(&world.store().join("runs"))
        .iter()
        .map(|text| {
            let manifest: serde_json::Value = serde_json::from_str(text).unwrap();
            manifest["comparable"]["values"]
                .as_array()
                .unwrap()
                .iter()
                .find(|value| value["path"] == "skills.demo")
                .unwrap()["value"]["tag"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    tags.sort();
    tags.dedup();
    assert_eq!(tags, ["v1", "v2"], "one pin for each level");
    world.remove();
}

/// Guards: ruling 2 through the binary -- two table levels that pin to one content (one tag and
/// commit, read from two checkouts) are refused before any job exists, and the refusal names both
/// levels.
/// Oracle: the two checkouts, `skills` and its clone `skills2`, written in the experiment.
/// Bite: skip the equality check between levels.
#[test]
fn t3_cli_equal_reference_levels_are_refused() {
    let world = world();
    let first = world.skills.display().to_string();
    let second = format!("{first}2");
    run_git(
        world.skills.parent().unwrap(),
        &["clone", "-q", first.as_str(), second.as_str()],
    );
    world.declare_skill_levels(
        &format!(
            "[{{source = \"{first}\", path = \".claude/skills/demo\", tag = \"v1\"}}, {{source = \"{second}\", path = \".claude/skills/demo\", tag = \"v1\"}}]"
        ),
    );
    let out = world.launch();
    let stderr = stderr_of(&out);
    assert!(!out.status.success(), "the launcher refuses\n{stderr}");
    for source in [&first, &second] {
        assert!(
            stderr.contains(&format!("\\\"source\\\":\\\"{source}\\\"")),
            "the refusal names the level read from {source}\n{stderr}"
        );
    }
    assert!(
        String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        "no job id is printed"
    );
    world.remove();
}

/// Guards: references as the levels of a factor run through the binary: two instruction files
/// named by reference at `instructions.global.claude-code` are pinned once each, laid out at the
/// harness's instruction file, and run as two cells, beside the skill the file fixes.
///
/// Oracle: the SHA-256 digests of the two files' bytes, computed here with `Digest::of_bytes`; the
/// manifests of the two sealed runs hold each digest and no `source`.
///
/// Bite: leave the cells' raw tables unpinned, and the run is refused at planning because the
/// harness cannot read a table as an instruction text.
#[test]
fn instruction_references_as_factor_levels_run_as_two_cells() {
    let world = world();
    run_two_instruction_cells(&world);
    world.remove();
}

/// Guards: gate 7 of `manifest_v2` — an experiment that configures no skill, whose only factor is
/// an `instructions.global.claude-code` reference with two files, plans, stages and runs through
/// the binary: two sealed runs, each pinning one file, and no manifest names a skill.
///
/// Oracle: the SHA-256 digests of the two files' bytes, computed here with `Digest::of_bytes`; the
/// sealed-run count and the manifests the store holds.
///
/// Bite: require a skill at planning (the run is refused and seals nothing), or lay the second
/// file over the first (one digest is missing).
#[test]
fn an_experiment_with_no_skill_runs_on_instruction_references_alone() {
    let world = world();
    world.drop_skill();
    run_two_instruction_cells(&world);
    let layout = StoreLayout::new(&world.store());
    assert!(
        manifests_under(&layout.runs_dir())
            .iter()
            .all(|text| !text.contains("skills.")),
        "no manifest names a skill"
    );
    world.remove();
}

/// Adds the factor `instructions.global.claude-code` over two files to the world's experiment,
/// runs it, and checks two sealed runs, each holding one file's digest and no written source.
fn run_two_instruction_cells(world: &World) {
    let dir = world.experiment.parent().expect("a directory").join("refs");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.md"), "be brief\n").unwrap();
    fs::write(dir.join("b.md"), "be thorough\n").unwrap();
    let mut text = fs::read_to_string(&world.experiment).unwrap();
    text.push_str("\n[[factors]]\npath = \"instructions.global.claude-code\"\nlevels = [{source = \"refs\", path = \"a.md\"}, {source = \"refs\", path = \"b.md\"}]\n");
    fs::write(&world.experiment, text).unwrap();
    let out = world.launch();
    let stderr = stderr_of(&out);
    assert!(out.status.success(), "the launcher exits 0\n{stderr}");
    until("two sealed runs", Duration::from_secs(90), || {
        world.sealed_runs() >= 2
    });
    world.assert_sealed(2);
    let layout = StoreLayout::new(&world.store());
    let manifests = manifests_under(&layout.runs_dir());
    for bytes in [&b"be brief\n"[..], &b"be thorough\n"[..]] {
        let digest = candler_schemas::primitives::Digest::of_bytes(bytes).to_string();
        assert!(
            manifests.iter().any(|text| text.contains(&digest)),
            "a manifest holds the pin {digest}"
        );
    }
    assert!(
        manifests.iter().all(|text| !text.contains("\"refs\"")),
        "no manifest holds the written source"
    );
}

/// Guards: a two-factor experiment, two instruction files by reference crossed with two models,
/// is planned, run and recorded through the binary: four sealed runs, and each run's `treatment`
/// names its level of both factors, so the four runs hold the four distinct pairs.
///
/// Oracle: the SHA-256 digests of the two files' bytes, computed here, and the two model names
/// written in the experiment; the pairs are read from the manifests the store holds.
///
/// Bite: record a level from the cell's values and not the plan, or resolve the factor-level
/// reference once, and two runs share a pair.
#[test]
fn a_reference_factor_crossed_with_models_is_recorded_level_by_level() {
    let world = world();
    let dir = world.experiment.parent().expect("a directory").join("refs");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.md"), "be brief\n").unwrap();
    fs::write(dir.join("b.md"), "be thorough\n").unwrap();
    let mut text = fs::read_to_string(&world.experiment).unwrap();
    text = text.replace(
        "levels = [\"fixture-model\"]",
        "levels = [\"fixture-model\", \"other-model\"]",
    );
    text.push_str("\n[[factors]]\npath = \"instructions.global.claude-code\"\nlevels = [{source = \"refs\", path = \"a.md\"}, {source = \"refs\", path = \"b.md\"}]\n");
    fs::write(&world.experiment, text).unwrap();
    let out = world.launch();
    assert!(
        out.status.success(),
        "the launcher exits 0\n{}",
        stderr_of(&out)
    );
    until("four sealed runs", Duration::from_secs(120), || {
        world.sealed_runs() >= 4
    });
    world.assert_sealed(4);
    let layout = StoreLayout::new(&world.store());
    let mut pairs = std::collections::BTreeSet::new();
    for text in manifests_under(&layout.runs_dir()) {
        let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
        let record = manifest["treatment"].as_array().expect("a record");
        let level = |factor: &str| {
            record
                .iter()
                .find(|entry| entry["factor"] == factor)
                .map_or_else(
                    || panic!("no level of {factor}: {record:?}"),
                    |entry| entry["level"][0]["value"].clone(),
                )
        };
        assert_eq!(record.len(), 2, "one entry for each factor: {record:?}");
        pairs.insert((
            level("instructions.global.claude-code")["claude-code"]["digest"].to_string(),
            level("model.id").to_string(),
        ));
    }
    assert_eq!(pairs.len(), 4, "four distinct pairs of levels: {pairs:?}");
    for bytes in [&b"be brief\n"[..], &b"be thorough\n"[..]] {
        let digest = candler_schemas::primitives::Digest::of_bytes(bytes).to_string();
        assert!(
            pairs.iter().any(|(held, _)| held.contains(&digest)),
            "a pair holds the pin {digest}"
        );
    }
    world.remove();
}
