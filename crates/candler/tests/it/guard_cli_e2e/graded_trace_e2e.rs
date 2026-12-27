//! A real run on each harness, graded by a plug-in from what its trace says.
//!
//! The rig: real Claude Code and real OpenCode, each in its agent base image, behind the
//! production gateway sidecar, against the scripted fake model (model `g1`). The script is two
//! shell commands, `printf ... > answer.txt` (exit 0) and `exit 3`, then the call of the tool
//! `stamp` of the server `parity`, a real MCP server the cell declares. `candler evaluate` grades
//! each sealed run with a plug-in kind that declares `needs.trace` and
//! `needs.artifacts = ["outputs/answer.txt"]`, which the context serves as `answer.txt`. The same
//! run shows the server installed: among the run's resolved `mcp.*` values and in the file the
//! harness reads.
use candler_schemas::listing::JobStarted;
use candler_test_std::wait::{poll, until};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

use super::i8_e2e::{Made, fake_host, must};
use super::{docker, real_docker};
use crate::support::cli_run::{World, world};
use crate::support::seam::{self, entries_under, sync_environment};

/// The credential the fake model demands and the experiment's secret supplies.
pub(super) const TOKEN: &str = "parity-fixture-token-0123456789";

/// The server the cell declares.
const SERVER: &str = "parity";

/// The text the fixture's tool returns.
const STAMP: &str = "parity-stamp-5c1e";

/// The id the fake model gives its call to the tool, which the answer to the call carries back.
const CALL_ID: &str = "toolu_fake_stamp";

/// The answers to the call `call_id` among the requests the fake model recorded after the first
/// `skip`: whether each is an error, and its text.
pub(super) fn answers_to(records: &str, skip: usize, call_id: &str) -> Vec<(bool, String)> {
    let mut found = Vec::new();
    for line in records.lines().skip(skip) {
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let blocks = record["body"]["messages"]
            .as_array()
            .and_then(|messages| messages.last())
            .and_then(|message| message["content"].as_array());
        for block in blocks.into_iter().flatten() {
            if block["type"] == "tool_result" && block["tool_use_id"] == call_id {
                let text = block["content"].as_str().map_or_else(
                    || block["content"].to_string(),
                    str::to_owned, // BORROW: .to_owned() makes the owned text
                );
                found.push((block["is_error"] == true, text));
            }
        }
    }
    found
}

/// The scripted fake model, running in a container, and what a job needs to reach it.
pub(super) struct Fake {
    pub(super) container: String,
    /// The model's address as the job's containers reach it.
    pub(super) endpoint: String,
    /// Its CA certificate, which the machine setting `[gateway] upstream_ca` names.
    pub(super) ca: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

/// Builds the fake model's image under a tag of `label`, starts it with the fixture's token and
/// the settings `env` (each `NAME=value`), waits until it is ready and copies its CA out. The image
/// and the container go to `made`.
pub(super) fn start_fake(real: &Path, made: &mut Made, label: &str, env: &[String]) -> Fake {
    let host = fake_host(real);
    let publish = format!(
        "{}::8443",
        if cfg!(target_os = "linux") {
            host.as_str()
        } else {
            "127.0.0.1"
        }
    );
    let context = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../candler-core/assets/docker/fakemodel"
    );
    let tag = format!("candler-fakemodel:{label}-{}", std::process::id());
    let tagged = format!("candler.test={label}");
    must(
        real,
        &["build", "-q", "--label", &tagged, "-t", &tag, context],
    );
    made.images.push(must(
        real,
        &["image", "inspect", "--format", "{{.Id}}", &tag],
    ));
    let token = format!("FAKE_TOKEN={TOKEN}");
    let named = format!("FAKE_HOST={host}");
    let mut words = vec![
        "run", "-d", "--label", &tagged, "-p", &publish, "-e", &token, "-e", &named,
    ];
    for setting in env {
        words.extend(["-e", setting.as_str()]);
    }
    words.push(&tag);
    let fake = must(real, &words);
    made.containers.push(fake.clone()); // BORROW: the cleanup owns its ids
    let port = must(real, &["port", &fake, "8443/tcp"])
        .lines()
        .next()
        .and_then(|line| line.rsplit(':').next())
        .expect("a host port")
        .to_owned();
    until(
        "the fake model to be ready",
        Duration::from_secs(30),
        || {
            docker(real, &["exec", &fake, "test", "-f", "/tmp/fake/ca.pem"])
                .status
                .success()
                && docker(real, &["logs", &fake])
                    .stdout
                    .windows(5)
                    .any(|w| w == b"ready")
        },
    );
    let dir = tempfile::tempdir().unwrap();
    let ca = dir.path().join("ca.pem");
    must(
        real,
        &[
            "cp",
            &format!("{fake}:/tmp/fake/ca.pem"),
            &ca.display().to_string(),
        ],
    );
    Fake {
        container: fake,
        endpoint: format!("https://{host}:{port}"),
        ca,
        _dir: dir,
    }
}

/// What the fake model has recorded so far: nothing before its first request.
pub(super) fn records(real: &Path, fake: &str) -> String {
    let out = docker(real, &["exec", fake, "cat", "/tmp/fake/records.jsonl"]);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The program and arguments of a rendered server entry, whether the file keeps them as a command
/// and its arguments or as one list.
fn argv_of(entry: &Value) -> Vec<Value> {
    if let Some(list) = entry["command"].as_array() {
        return list.clone(); // BORROW: .clone() copies the list
    }
    std::iter::once(entry["command"].clone()) // BORROW: .clone() copies the program
        .chain(entry["args"].as_array().into_iter().flatten().cloned()) // BORROW: .cloned() copies the arguments
        .collect()
}

/// What a run of one harness stored: the resolved `mcp.*` values `candler inspect` shows, and the
/// MCP files its driver rendered at the place the harness reads (the parsed files below the run's
/// workspace or home that end in the path).
struct Observed {
    mcp: Value,
    rendered: Vec<Value>,
}

/// Reads back what the sealed run in `run_dir` stored, the MCP file being the one `place` names:
/// the directory of the run it is written under and the path it ends in.
fn observe(world: &World, run_dir: &Path, place: (&str, &str)) -> Observed {
    let inspected = Command::new(env!("CARGO_BIN_EXE_candler"))
        .arg("inspect")
        .arg(run_dir)
        .current_dir(&world.work)
        .env_remove("CANDLER_STORE")
        .env("XDG_STATE_HOME", &world.state)
        .output()
        .unwrap();
    assert!(inspected.status.success(), "inspect exits 0: {inspected:?}");
    let record: Value = serde_json::from_slice(&inspected.stdout).unwrap();
    let rendered = entries_under(&run_dir.join(place.0))
        .into_iter()
        .filter(|path| path.ends_with(place.1))
        .filter_map(|path| serde_json::from_slice(&fs::read(path).ok()?).ok())
        .collect();
    Observed {
        rendered,
        mcp: record["mcp"].clone(), // BORROW: .clone() copies the member
    }
}

/// What is wrong with the installation of the server `parity` in `seen`, one line each: the
/// resolved `mcp.*` values lack it, or the file the harness reads at `place` holds another command
/// than the resolved one.
fn installation_problems(seen: &Observed, place: (&str, &str)) -> Vec<String> {
    let mut problems = Vec::new();
    if seen
        .mcp
        .get(format!("mcp.servers.{SERVER}.command"))
        .is_none()
    {
        problems.push(format!("no mcp.servers.{SERVER} in {}", seen.mcp));
    }
    let resolved: Vec<Value> =
        std::iter::once(seen.mcp[format!("mcp.servers.{SERVER}.command")].clone())
            .chain(
                seen.mcp[format!("mcp.servers.{SERVER}.args")]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .cloned(),
            )
            .collect(); // BORROW: .clone() and .cloned() copy the resolved values
    let rendered: Vec<Vec<Value>> = seen
        .rendered
        .iter()
        .map(|config| {
            argv_of(
                config
                    .pointer("/mcpServers")
                    .or_else(|| config.pointer("/mcp/servers"))
                    .map_or(&Value::Null, |held| &held[SERVER]),
            )
        })
        .collect();
    if rendered != [resolved.clone()] {
        problems.push(format!(
            "the rendered file(s) at {place:?} hold {rendered:?}, the resolved command is {resolved:?}"
        ));
    }
    problems
}

/// A job the real `candler run` ran to its end: its world and the store its runs are sealed in.
pub(super) struct Ran {
    pub(super) world: World,
    pub(super) store: PathBuf,
    pub(super) log: String,
}

/// Runs the experiment `text` with the real `candler run` against the fake model at `endpoint`
/// (`stage` puts what the experiment's inputs need in the world first), waits for the job to
/// end, and returns where it stored its runs.
pub(super) fn run_job(
    text: &str,
    endpoint: &str,
    ca: &Path,
    made: &mut Made,
    stage: impl FnOnce(&World),
) -> Ran {
    let world = world();
    stage(&world);
    let config = world.root.join("config");
    fs::create_dir_all(config.join("candler")).unwrap();
    fs::write(
        config.join("candler").join("config.toml"),
        format!("[gateway]\nupstream_ca = \"{}\"\n", ca.display()),
    )
    .unwrap();
    fs::write(world.work.join("env.lock"), "").unwrap();
    let written = text
        .replace("http://127.0.0.1:9", endpoint)
        .replace("@SKILLS@", &world.skills.display().to_string());
    fs::write(&world.experiment, written).unwrap();

    let launched = Command::new(env!("CARGO_BIN_EXE_candler"))
        .arg("run")
        .arg(&world.experiment)
        .args([
            "--set",
            "isolation.build.lock=env.lock",
            "--set",
            "model.token_secret=FIXTURE_TOKEN",
        ])
        .current_dir(&world.work)
        .env_remove("CANDLER_STORE")
        .env("XDG_STATE_HOME", &world.state)
        .env("XDG_CONFIG_HOME", &config)
        .env("FIXTURE_TOKEN", TOKEN)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&launched.stdout).into_owned();
    assert!(
        launched.status.success(),
        "the launcher exits 0: {stdout}\n{}",
        String::from_utf8_lossy(&launched.stderr)
    );
    let job = serde_json::from_slice::<JobStarted>(&launched.stdout)
        .unwrap()
        .job
        .to_string();
    made.jobs.push(job.clone()); // BORROW: the cleanup owns the job id
    let store = world.store();
    let events = store.join("jobs").join(&job).join("events.jsonl");
    let ended = poll(Duration::from_secs(600), || {
        fs::read_to_string(&events).is_ok_and(|log| log.contains("job.ended"))
    });
    let log = fs::read_to_string(&events).unwrap_or_default()
        + &fs::read_to_string(events.with_file_name("supervisor.log")).unwrap_or_default();
    assert!(ended, "the job ends\n{log}");
    Ran { world, store, log }
}

/// A run `candler run` sealed in its own world.
pub(super) struct Sealed {
    /// The world the run was made in; dropping it removes its directories.
    pub(super) world: World,
    /// The run's directory in the world's store.
    pub(super) run_dir: PathBuf,
}

/// Runs the experiment `text` as [`run_job`] does, with the server `parity` staged as its input,
/// and returns its one sealed run.
pub(super) fn seal(text: &str, endpoint: &str, ca: &Path, made: &mut Made) -> Sealed {
    let Ran { world, store, log } = run_job(text, endpoint, ca, made, |world| {
        let inputs = world.root.join("inputs").join("servers");
        fs::create_dir_all(&inputs).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/parity/parity_mcp.py"),
            inputs.join("parity_mcp.py"),
        )
        .unwrap();
    });
    let run_dir = fs::read_dir(store.join("runs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.join("run.done").is_file())
        .unwrap_or_else(|| panic!("a sealed run\n{log}"));
    Sealed { world, run_dir }
}

/// The experiment both cells share, with the line `[harness]` names left as `@HARNESS@`: the
/// shape's model replaced by `model`, its prompt by `prompt`, and the server `parity` declared.
pub(super) fn base_experiment(model: &str, prompt: &str) -> String {
    let shape = world();
    let text = fs::read_to_string(&shape.experiment)
        .unwrap()
        .replace(&shape.skills.display().to_string(), "@SKILLS@");
    text.replace("\"plan\"", "\"bypassPermissions\"")
        .replace("\"fixture-model\"", &format!("\"{model}\""))
        .replace("say hello", prompt)
        .replace("wall_s = 30", "wall_s = 300")
        .replacen(
            "[harness]\nname = \"claude-code\"",
            "[harness]\nname = \"@HARNESS@\"",
            1,
        )
        + &format!(
            "\n[fixed.mcp.servers.{SERVER}]\ncommand = \"python3\"\nargs = [\"servers/parity/parity_mcp.py\"]\n\n\
             [[inputs]]\nkind = \"servers\"\npath = \"inputs/servers\"\nat = \"servers/parity\"\n"
        )
}

/// The command that writes the answer file and exits 0.
const WRITE: &str = "printf 'graded-answer-3f9a\\n' > answer.txt";

/// What [`WRITE`] leaves in the file.
const ANSWER: &str = "graded-answer-3f9a\n";

/// The command that exits 3.
const EXIT: &str = "exit 3";

/// The suite of one gate whose params are the script's: each command with the exit status it
/// must show in the trace, the origin of the stamp call and the answer file.
fn suite(shell: &[(&str, i32)]) -> String {
    let calls: Vec<Value> = shell
        .iter()
        .map(|(command, code)| json!({"argv": [command], "exit": code}))
        .collect();
    let document = json!({
        "schema": "suite/1",
        "expectations": [{
            "id": "G1",
            "role": "gate",
            "kind": "graded_run",
            "depends_on": [],
            "evaluator": {"name": "graded-trace", "range": "^0.1"},
            "params": {
                "origin": {"kind": "mcp", "server": SERVER, "tool": "stamp"},
                "shell": calls,
                "artifact": {"path": "answer.txt", "text": ANSWER},
            },
        }],
    });
    toml::to_string(&document).unwrap()
}

/// The commands of the shell calls the fake model made in the requests after the first `skip`
/// records, in order, as the longest conversation among them holds them.
fn scripted_commands(records: &str, skip: usize) -> Vec<String> {
    let mut longest: Vec<String> = Vec::new();
    let mut size = 0;
    for line in records.lines().skip(skip) {
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let messages = record["body"]["messages"].as_array();
        let held = messages.map_or(0, Vec::len);
        let commands: Vec<String> = messages
            .into_iter()
            .flatten()
            .filter(|message| message["role"] == "assistant")
            .flat_map(|message| message["content"].as_array().into_iter().flatten())
            .filter(|block| block["type"] == "tool_use" && block["input"]["command"].is_string())
            .filter_map(|block| {
                block["input"]["command"].as_str().map(str::to_owned) // BORROW: .to_owned() makes each command owned
            })
            .collect();
        if held >= size {
            size = held;
            longest = commands;
        }
    }
    longest
}

/// Grades the sealed run of `world` with the plug-in and returns what went wrong, one line each:
/// an evaluation that fails, or an outcome that is not one pass.
fn graded(world: &World) -> Vec<String> {
    let manifest = seam::plugin(world, &seam::fixture("graded-trace"));
    let suite_file = world.root.join("suite.toml");
    fs::write(&suite_file, suite(&[(WRITE, 0), (EXIT, 3)])).unwrap();
    sync_environment(world);
    let evaluated = seam::evaluate(world, &manifest, &suite_file);
    let stdout = String::from_utf8_lossy(&evaluated.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&evaluated.stderr).into_owned();
    if !evaluated.status.success() {
        return vec![format!(
            "evaluate exits {:?}\nstdout: {stdout}\nstderr: {stderr}",
            evaluated.status
        )];
    }
    let mut problems = Vec::new();
    match serde_json::from_str::<Value>(&stdout) {
        Ok(report) if report["failed_requests"] == json!([]) => {}
        Ok(report) => problems.push(format!("the evaluation refused a request: {report}")),
        Err(error) => problems.push(format!("the report is not JSON ({error}): {stdout}")),
    }
    let outcomes = seam::outcome_records(world);
    // INDEX: `outcomes[0]` is read only when the length on the left of `||` is not 1
    if outcomes.len() != 1 || outcomes[0]["status"] != "pass" {
        problems.push(format!("the kind did not pass once: {outcomes:?}"));
    }
    problems
}

/// Guards: README (a run's trace is "graded" and each tool call is censused: a plug-in that
/// needs the trace sees each shell call's command and exit status and each MCP call's server and
/// tool, on every harness; an MCP server of a cell is installed alike on every harness) -- one
/// experiment, run with the real `candler run` on Claude Code and on `OpenCode` and graded with
/// `candler evaluate`, passes a kind that declares `needs.trace` and
/// `needs.artifacts = ["outputs/answer.txt"]` (served as `answer.txt`) only when its trace
/// holds, for each of the two shell commands, the pair of the command's argv and its exit
/// status, the origin of the `stamp` call, and the served `answer.txt` holds the text the first
/// command wrote. On each harness the model also receives the tool's text, the declared server is
/// among the run's resolved `mcp.*` values, and the file the harness reads holds the resolved
/// command. The containers the job made are gone when the guard ends.
///
/// Oracle: the fake model's own script: the commands it sent (read back from the requests it
/// recorded), the exit statuses a shell gives them (0 and 3), and the server and tool it calls; the
/// text the fixture's tool returns; the server name and command the cell declares.
///
/// Bite: `assemble` serving no trace (the kind's outcome is a fail), or `tool_drafts` of the
/// `OpenCode` reader writing no `exit` (the `OpenCode` row fails, the Claude Code row does not), or
/// a driver that renders no server in the file the harness reads (the installation row fails).
#[test]
#[ignore = "needs Docker; run with --run-ignored only"]
fn graded_run_sees_trace() {
    let real = real_docker();
    let mut made = Made::default();
    made.real.clone_from(&real); // BORROW: the cleanup owns its client path
    let script = json!([WRITE, EXIT]).to_string();
    let fake = start_fake(
        &real,
        &mut made,
        "graded-trace",
        &[format!("FAKE_G1_COMMANDS={script}")],
    );
    let base = base_experiment(
        "g1",
        "Run the commands you are given, call the MCP tool stamp of the server parity, then reply done.",
    );
    let mut failures = Vec::new();
    let mut skip = records(&real, &fake.container).lines().count();
    // each driver's MCP file: the directory of the run it is written under, and its path there
    for (harness, place) in [
        ("claude-code", ("workspace", ".mcp.json")),
        ("opencode", ("home", "opencode/opencode.json")),
    ] {
        let Sealed { world, run_dir } = seal(
            &base.replace("@HARNESS@", harness),
            &fake.endpoint,
            &fake.ca,
            &mut made,
        );
        let recorded = records(&real, &fake.container);
        let sent = scripted_commands(&recorded, skip);
        if sent != [WRITE, EXIT] {
            let requests: Vec<String> = recorded
                .lines()
                .skip(skip)
                .map(|line| {
                    let record: Value = serde_json::from_str(line).unwrap_or_default();
                    format!("{}/{}", record["decision"], record["body"]["tools"])
                })
                .collect();
            failures.push(format!(
                "{harness}: the model's commands were {sent:?}; requests: {requests:?}"
            ));
        }
        let answers = answers_to(&recorded, skip, CALL_ID);
        if !answers
            .iter()
            .any(|(error, text)| !error && text.contains(STAMP))
        {
            failures.push(format!(
                "{harness}: the model never received the stamp from the tool: {answers:?}"
            ));
        }
        skip = recorded.lines().count();
        failures.extend(
            installation_problems(&observe(&world, &run_dir, place), place)
                .into_iter()
                .map(|problem| format!("{harness}: {problem}")),
        );
        if !run_dir.join("trace.jsonl").is_file() {
            failures.push(format!("{harness}: the run stored no trace"));
        }
        failures.extend(
            graded(&world)
                .into_iter()
                .map(|problem| format!("{harness}: {problem}")),
        );
    }
    // what the product left behind, by the labels of the jobs it ran: the machine's other
    // containers are not this guard's to count
    for job in &made.jobs {
        let label = format!("label=candler.job={job}");
        for args in [["ps", "-aq"], ["network", "ls"]] {
            let mut words = args.to_vec();
            if args[0] == "network" {
                words.push("-q");
            }
            words.extend(["--filter", &label]);
            let left = must(&real, &words);
            if !left.is_empty() {
                failures.push(format!("{} of {label} left behind: {left}", args[0]));
            }
        }
    }
    drop(made);
    assert!(failures.is_empty(), "{failures:#?}");
}
