//! Guards for the verbs that observe: `resolve` prints every value with its source from a real
//! preflight and starts nothing, `ls` lists the experiments of a project, `watch` prints JSON lines
//! by default and progress with `--live`, and `ps` shows what each job runs. The binary is the
//! real one, run from a directory outside the project with the PATH-fake docker client of
//! `support/cli_run.rs`.
#![cfg(test)]
use candler_test_std::lock::is_held;
use candler_test_std::wait::{HANG, poll, until};

use crate::support::cli_run;
use candler_test_std::oracle::copy_tree;

// The terminal rules are pure and use nothing of the binary, so the guard reads the file itself:
// the binary's modules are not reachable from a test crate.
#[expect(
    dead_code,
    reason = "this guard reads the rules, not the painter every verb uses"
)]
#[path = "../../src/commands/term.rs"]
mod term;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use candler_core::evaluation::engine::RunSelection;
use candler_core::jobs::dir::JobDir;
use candler_core::jobs::events::JobEvents;
use candler_core::jobs::model::{EvaluateSpec, JobSpec};
use candler_core::jobs::runtime::session::SPEC_FILE;
use candler_core::resolve::layers::Resolution;
use candler_core::runner::plan::experiment_of;
use candler_core::store::Store;
use candler_core::store::layout::StoreLayout;
use candler_core::supervise::EventSink as _;
use candler_schemas::execution::{
    EventPayload, ExperimentFile, JobEnd, JobRecord, JobState, SupervisorIdentity,
};
use candler_schemas::listing::{JobStarted, ResolutionReport};
use candler_schemas::primitives::{Digest, JobId};
use candler_schemas::process::ProcessStart;
use candler_test_core::fixtures::manifest::CellSpec;
use candler_test_core::fixtures::store::seal;
use serde_json::{Value, json};
use tempfile::TempDir;

use cli_run::{SECRET_NAME, World, world};

/// The value the fixture secret holds in the worlds of this file.
const TOKEN: &str = "fixture-token-0123456789";

/// A stand-in for the endpoint's model list: it answers `200` to the right bearer token and `401`
/// to any other, and keeps the request line and verdict of every request it saw.
struct Models {
    port: u16,
    seen: Arc<Mutex<Vec<(String, bool)>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Models {
    fn start(token: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen: Arc<Mutex<Vec<(String, bool)>>> = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let want = format!("Bearer {token}");
        let (log, halt) = (Arc::clone(&seen), Arc::clone(&stop));
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming() {
                if halt.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                Self::answer(stream, &want, &log);
            }
        });
        Self {
            port,
            seen,
            stop,
            handle: Some(handle),
        }
    }

    fn answer(stream: TcpStream, want: &str, log: &Mutex<Vec<(String, bool)>>) {
        let mut reader = BufReader::new(stream);
        let mut first = String::new();
        if reader.read_line(&mut first).is_err() {
            return;
        }
        let mut ok = false;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("authorization")
            {
                ok = value.trim() == want;
            }
        }
        log.lock().unwrap().push((first.trim().to_owned(), ok));
        let reply = if ok {
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}"
        } else {
            "HTTP/1.1 401 Unauthorized\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}"
        };
        drop(reader.get_mut().write_all(reply.as_bytes()));
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn requests(&self) -> Vec<(String, bool)> {
        self.seen.lock().unwrap().clone()
    }
}

impl Drop for Models {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        drop(TcpStream::connect(("127.0.0.1", self.port)));
        if let Some(handle) = self.handle.take() {
            drop(handle.join());
        }
    }
}

/// `candler resolve` on the world's experiment, from the world's working directory, with the
/// configuration home inside the world.
fn resolve(world: &World, endpoint: &str, extra: &[&str], secret_value: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_candler"));
    command
        .arg("resolve")
        .arg(&world.experiment)
        .arg("--set")
        .arg("isolation.build.lock=env.lock")
        .arg("--set")
        .arg(format!("model.endpoint={endpoint}"))
        .arg("--set")
        .arg(format!("model.token_secret={SECRET_NAME}"))
        .args(extra)
        .current_dir(&world.work)
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()))
        .env("HOME", world.root.join("home"))
        .env("XDG_STATE_HOME", &world.state)
        .env("XDG_CONFIG_HOME", world.root.join("cfg"))
        .stdin(Stdio::null());
    if let Some(value) = secret_value {
        command.env(SECRET_NAME, value);
    }
    command.output().unwrap()
}

/// The lines of `out` split at tabs, by their first column.
fn table(out: &Output) -> BTreeMap<String, Vec<String>> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            let cols: Vec<String> = line.split('\t').map(str::to_owned).collect();
            (cols[0].clone(), cols)
        })
        .collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Writes `text` to `path`, making the directory first.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The docker calls of `world` that create or start a container.
fn container_calls(world: &World) -> Vec<String> {
    world
        .calls()
        .lines()
        .filter(|line| {
            line.starts_with("create ")
                || line.starts_with("start ")
                || line.starts_with("network create")
        })
        .map(str::to_owned)
        .collect()
}

/// Guards: `resolve` refuses a replicate count the plan refuses, with the same record: `0` from
/// `--set` and from `[fixed]` is `experiment.count_zero` at `/replicates`, and a `[fixed]` count
/// that differs from the file's own is `experiment.replicates_conflict`.
///
/// Oracle: the codes and the pointer, written by hand.
///
/// Bite: leave the cell check without the replicate count.
#[test]
fn o1_resolve_refuses_a_replicate_count_the_plan_refuses() {
    let world = world();
    let models = Models::start(TOKEN);
    let out = resolve(
        &world,
        &models.url(),
        &["--set", "replicates=0"],
        Some(TOKEN),
    );
    let record: serde_json::Value = serde_json::from_str(text(&out.stderr).trim_end()).unwrap();
    assert_eq!(record["code"], "experiment.count_zero", "{record}");
    assert_eq!(record["path"], "/replicates", "{record}");
    let original = fs::read_to_string(&world.experiment).unwrap();
    fs::write(
        &world.experiment,
        original.replace("[fixed]\n", "[fixed]\nreplicates = 4\n"),
    )
    .unwrap();
    let out = resolve(&world, &models.url(), &[], Some(TOKEN));
    let record: serde_json::Value = serde_json::from_str(text(&out.stderr).trim_end()).unwrap();
    assert_eq!(record["code"], "experiment.replicates_conflict", "{record}");
    assert_eq!(record["path"], "/replicates", "{record}");
    world.remove();
}

/// Guards: `resolve --set replicates=<v>` refuses a value that is no count with the record the
/// op API's planning gives it (`guard_silent_acceptance`, the rows of the same three values): the
/// code `experiment.replicates_not_count` at `/replicates`, and a message that gives the range.
///
/// Oracle: the code, the pointer and the range, written by hand.
///
/// Bite: `resolve` reads the count in its own layer, so `-1` is refused as "not a whole number"
/// under a code of its own and `5000000000` as a cost cap that is not positive.
#[test]
fn o1_resolve_refuses_what_is_no_replicate_count_as_the_plan_does() {
    let world = world();
    let models = Models::start(TOKEN);
    for value in ["-1", "2.5", "5000000000"] {
        let set = format!("replicates={value}");
        let out = resolve(&world, &models.url(), &["--set", set.as_str()], Some(TOKEN));
        let record: serde_json::Value = serde_json::from_str(text(&out.stderr).trim_end()).unwrap();
        assert_eq!(
            record["code"], "experiment.replicates_not_count",
            "{value}: {record}"
        );
        assert_eq!(record["path"], "/replicates", "{value}: {record}");
        let message = record["message"].as_str().unwrap_or_default();
        assert!(message.contains("1 to 4294967295"), "{value}: {message}");
    }
    world.remove();
}

/// Guards: `resolve` accepts a valid experiment whose `skills.demo` factor has two table
/// levels, each its own skills commit: every level has a resolution, so no level is reported
/// unresolved.
///
/// Oracle: the exit code and the two tags, written here; `run` plans the same file to two cells.
///
/// Bite: give the cell check one resolution for every level.
#[test]
fn o1_resolve_accepts_an_experiment_with_two_treatment_levels() {
    let world = world();
    let models = Models::start(TOKEN);
    world.tag_new_commit("v2");
    let source = world.skills.display().to_string();
    world.declare_skill_levels(&format!(
        "[{{source = \"{source}\", path = \".claude/skills/demo\", tag = \"v1\"}}, {{source = \"{source}\", path = \".claude/skills/demo\", tag = \"v2\"}}]"
    ));
    let out = resolve(&world, &models.url(), &[], Some(TOKEN));
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(!stderr.contains("has no resolution"), "{stderr}");
    world.remove();
}

/// Guards: a treatment level that cannot be resolved is reported the same way whether it is the
/// first level or a later one: the refusal on stderr is the reference preflight's, and it names the
/// missing tag.
///
/// Oracle: the exit code and the stdout and stderr of two real runs, one with the missing tag in
/// the first level and one with it in the second; the tags are written here.
///
/// Bite: a later level's preflight failure is worded or listed differently from the first one's.
#[test]
fn o1_resolve_reports_a_later_level_failure_like_a_first_one() {
    let world = world();
    let models = Models::start(TOKEN);
    let source = world.skills.display().to_string();
    let original = fs::read_to_string(&world.experiment).unwrap();
    let outputs: Vec<Output> = [("nope", "v1"), ("v1", "nope")]
        .iter()
        .map(|(first, second)| {
            fs::write(&world.experiment, &original).unwrap();
            world.declare_skill_levels(&format!(
                "[{{source = \"{source}\", path = \".claude/skills/demo\", tag = \"{first}\"}}, {{source = \"{source}\", path = \".claude/skills/demo\", tag = \"{second}\"}}]"
            ));
            resolve(&world, &models.url(), &[], Some(TOKEN))
        })
        .collect();
    let [first, later] = outputs.as_slice() else {
        unreachable!("two runs")
    };
    assert_eq!(first.status.code(), Some(2), "{}", text(&first.stderr));
    assert!(
        text(&first.stderr).contains("`refs/tags/nope^{commit}` does not name a commit"),
        "the refusal names the missing tag: {}",
        text(&first.stderr)
    );
    assert_eq!(text(&later.stdout), text(&first.stdout));
    assert_eq!(text(&later.stderr), text(&first.stderr));
    world.remove();
}

/// Guards: `resolve` builds each cell, so an absolute path in the `args` of a server (which `run`
/// refuses as `experiment.absolute_path`) and a malformed server written in a factor level are
/// refused by `resolve` too.
///
/// Oracle: the code and the side, written by hand; the paths and the factor are written here.
///
/// Bite: leave `resolve` at the resolved values, so neither input is refused.
#[test]
fn o1_resolve_refuses_what_a_cell_holds() {
    let world = world();
    let models = Models::start(TOKEN);
    let absolute = [
        "--set",
        "mcp.servers.fs.command=mcp-fs",
        "--set",
        "mcp.servers.fs.args=[\"/home/me/data\"]",
    ];
    let out = resolve(&world, &models.url(), &absolute, Some(TOKEN));
    let record: serde_json::Value = serde_json::from_str(text(&out.stderr).trim_end()).unwrap();
    assert_eq!(record["code"], "experiment.absolute_path", "{record}");
    let mut experiment = fs::read_to_string(&world.experiment).unwrap();
    experiment.push_str("\n[[factors]]\npath = \"mcp.servers.fs\"\nlevels = [{ command = 7 }]\n");
    fs::write(&world.experiment, experiment).unwrap();
    let out = resolve(&world, &models.url(), &[], Some(TOKEN));
    let record: serde_json::Value = serde_json::from_str(text(&out.stderr).trim_end()).unwrap();
    assert_eq!(record["code"], "experiment.cell_value_invalid", "{record}");
    world.remove();
}

/// Guards: a malformed MCP server (a `command` that is not text) is refused by `resolve` and by
/// `run` with the same record: the code `experiment.cell_value_invalid`, side `experiment`, and
/// the path of the server in the message.
///
/// Oracle: the code, the side and the path, written by hand; the server is set with `--set`.
///
/// Bite: read the servers leniently again in the verb, as the start check did, so `resolve` prints
/// the values and exits 0.
#[test]
fn o1_resolve_and_run_refuse_a_malformed_mcp_server_with_one_record() {
    let world = world();
    let models = Models::start(TOKEN);
    let set = ["--set", "mcp.servers.fs.command=7"];
    let resolved = resolve(&world, &models.url(), &set, Some(TOKEN));
    let ran = world.launch_with(&set);
    let records: Vec<serde_json::Value> = [&resolved, &ran]
        .iter()
        .map(|out| {
            assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
            let line = text(&out.stderr);
            serde_json::from_str(line.trim_end()).unwrap_or_else(|e| panic!("{e}: {line}"))
        })
        .collect();
    for record in &records {
        assert_eq!(record["code"], "experiment.cell_value_invalid", "{record}");
        assert_eq!(record["side"], "experiment", "{record}");
        let message = record["message"].as_str().unwrap_or_default();
        assert!(message.contains("mcp.servers.fs"), "{message}");
    }
    assert_eq!(records[0]["code"], records[1]["code"]);
    assert_eq!(records[0]["message"], records[1]["message"]);
    world.remove();
}

/// Guards: O1 — `candler resolve` prints every value and setting with its source from a real
/// preflight, from a directory outside the project, and starts no job and no agent. A project
/// `candler.toml` gives `plugins.dirs`, a user configuration gives `slots.count`, `--set` gives
/// one value, the experiment gives its own, the fake docker's image id is derived and the store
/// root is the core's default; a second run with `store.root` in the project shows that source.
/// The model list stand-in sees one `GET /v1/models` with the right token and nothing else.
///
/// Oracle: hand-written expectations (the source of each path, as the layers' order gives it);
/// the fake docker's call log and its list of handed-out containers; the store's directory.
///
/// Bite: a value printed with no source; a job directory written; an agent container created.
#[test]
fn o1_resolve_prints_every_value_with_its_source_and_starts_no_job() {
    let world = world();
    let models = Models::start(TOKEN);
    fs::create_dir_all(world.work.join("plugins")).unwrap();
    write(
        &world.work.join("candler.toml"),
        "[plugins]\ndirs = [\"plugins\"]\n",
    );
    write(
        &world.root.join("cfg").join("candler").join("config.toml"),
        "[slots]\ncount = 2\n",
    );
    let out = resolve(
        &world,
        &models.url(),
        &[
            "--set",
            "prompt.template=\"overridden\"",
            "--format",
            "text",
        ],
        Some(TOKEN),
    );
    let stderr = text(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {}\nstderr: {stderr}\ncalls:\n{}",
        text(&out.stdout),
        world.calls()
    );
    let lines = table(&out);
    for (path, cols) in &lines {
        assert_eq!(cols.len(), 3, "{path}: path, value and source: {cols:?}");
        assert!(
            !cols[1].is_empty() && !cols[2].is_empty(),
            "{path}: {cols:?}"
        );
    }
    let sorted: Vec<&String> = lines.keys().collect();
    let printed: Vec<String> = text(&out.stdout)
        .lines()
        .map(|l| l.split('\t').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        printed.iter().collect::<Vec<_>>(),
        sorted,
        "the lines are sorted by path"
    );
    let source = |path: &str| {
        lines
            .get(path)
            .unwrap_or_else(|| panic!("no line for {path}: {lines:?}"))[2]
            .clone()
    };
    assert_eq!(source("prompt.template"), "explicit_argument");
    assert_eq!(source("permission_mode"), "experiment_file");
    assert_eq!(source("plugins.dirs"), "project_config");
    assert_eq!(source("slots.count"), "user_config");
    assert_eq!(source("store.root"), "core_default");
    assert!(
        source("isolation.image").starts_with("derived image_id@1"),
        "{}",
        source("isolation.image")
    );
    assert_eq!(lines["prompt.template"][1], "\"overridden\"");
    assert_eq!(lines["slots.count"][1], "2");

    assert_eq!(container_calls(&world), Vec::<String>::new());
    assert!(
        world.handed_out().is_empty(),
        "an agent container was created"
    );
    assert!(
        !world
            .work
            .join(".candler")
            .join("store")
            .join("jobs")
            .exists(),
        "a job directory was written"
    );
    assert_eq!(
        models.requests(),
        [("GET /v1/models HTTP/1.1".to_owned(), true)],
        "one authenticated read of the model list and nothing else"
    );

    // The project names the store: its source is the project configuration.
    write(
        &world.work.join("candler.toml"),
        "[store]\nroot = \"mystore\"\n",
    );
    let out = resolve(&world, &models.url(), &["--format", "text"], Some(TOKEN));
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(table(&out)["store.root"][2], "project_config");
    assert!(!world.work.join("mystore").join("jobs").exists());
    world.remove();
}

/// Guards: O1 — `candler resolve` reports every failure at once: with two declared secrets unset,
/// an unreachable endpoint and a `plugins.dirs` entry that is not a directory, one run prints a
/// line for each with its check id, in the same output, and exits 2. A refused token is named as
/// refused, not as unreachable.
///
/// Oracle: hand-written expectations (the check ids and the two secret names).
///
/// Bite: the verb stopping at the first failure.
#[test]
fn o1_resolve_reports_every_failure_at_once_with_codes() {
    let world = world();
    let text_of = fs::read_to_string(&world.experiment).unwrap();
    let declared = format!("secrets = [\"{SECRET_NAME}\"]");
    assert!(text_of.contains(&declared));
    fs::write(
        &world.experiment,
        text_of.replace(&declared, "secrets = [\"ALPHA_SECRET\", \"BETA_SECRET\"]"),
    )
    .unwrap();
    write(
        &world.work.join("candler.toml"),
        "[plugins]\ndirs = [\"not_a_directory\"]\n",
    );
    let out = resolve(
        &world,
        "http://127.0.0.1:9",
        &["--set", "model.token_secret=ALPHA_SECRET"],
        None,
    );
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stdout}\n{stderr}");
    for id in [
        "secrets.secret_ALPHA_SECRET",
        "secrets.secret_BETA_SECRET",
        "plugins.dir_missing",
        "gateway.gateway_token",
    ] {
        assert!(
            stdout.lines().any(|line| line.contains(id)),
            "no line for {id}:\n{stdout}"
        );
    }
    assert!(stderr.contains("refused"), "{stderr}");
    assert!(!stdout.contains(TOKEN) && !stderr.contains(TOKEN));

    // A token the endpoint refuses is a refusal, and the same run still names the other failures.
    let models = Models::start("some-other-token");
    let out = resolve(
        &world,
        &models.url(),
        &["--set", "model.token_secret=ALPHA_SECRET"],
        None,
    );
    assert_eq!(out.status.code(), Some(2));
    drop(models);
    world.remove();
}

/// Guards: O1 — the gateway check reads the endpoint's model list with the secret as a bearer
/// token: the right token passes, a wrong one fails as refused (not as unreachable), and neither
/// the token nor the model list's body reaches the output. Oracle: a stand-in endpoint that
/// answers 200 only to the right token. Bite: a 401 read as a pass; the token printed.
#[test]
fn o1_resolve_checks_the_gateway_token_by_a_model_list_read() {
    let world = world();
    let models = Models::start("the-right-token");
    let out = resolve(&world, &models.url(), &["--format", "text"], Some(TOKEN));
    let stdout = text(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(2),
        "{stdout}\n{}",
        text(&out.stderr)
    );
    let refused: Vec<&str> = stdout
        .lines()
        .filter(|line| line.contains("gateway.gateway_token"))
        .collect();
    assert_eq!(refused.len(), 1, "{stdout}");
    assert!(
        refused[0].contains("the token was refused"),
        "{}",
        refused[0]
    );
    assert!(!stdout.contains(TOKEN) && !text(&out.stderr).contains(TOKEN));
    assert_eq!(
        models.requests(),
        [("GET /v1/models HTTP/1.1".to_owned(), false)]
    );
    world.remove();
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("observe")
}

/// `candler ls` with `args` from `cwd`, the home and the state inside `home`.
fn ls(cwd: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_candler"))
        .arg("--store")
        .arg(home.join("store"))
        .arg("ls")
        .args(["--format", "text"])
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("cfg"))
        .output()
        .unwrap()
}

/// The names of the files `ls` listed as experiments, with their cells and runs.
fn listed(out: &Output) -> BTreeMap<String, (String, String)> {
    text(&out.stdout)
        .lines()
        .filter_map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let name = Path::new(cols[0])
                .file_name()?
                .to_string_lossy()
                .into_owned();
            (cols.get(1) != Some(&"skipped"))
                .then(|| (name, (cols[1].to_owned(), cols[2].to_owned())))
        })
        .collect()
}

/// One sealed run in the store at `root` whose recorded values are those of the first cell of
/// `experiments/a.toml` of the fixture: `model.id` m1, `permission_mode` plan, the prompt
/// "say hello" and the cap of 30 seconds.
fn seed_run_of_a(root: &Path) {
    let store = Store::init(root).unwrap();
    let manifest = candler_test_core::fixtures::manifest::manifest(&CellSpec::of(&[
        ("budget.per_run.wall_s", json!(30)),
        ("model.id", json!("m1")),
        ("permission_mode", json!("plan")),
        ("prompt.template", json!("say hello")),
    ]));
    seal(&store, &manifest);
}

/// Guards: O2 — `candler ls` lists the experiments under `<project root>/experiments/` and the
/// paths it is given, from a directory inside the project but not at its root, each with its
/// declared cells and the stored runs that match it. The project's `experiments/` has `a` (two
/// cells) and `sub/b`; `elsewhere/c` and `other/d` and the working directory's own `e` are not
/// listed unless a path names them; a path that is a file lists that file. A stored run that
/// records the values of one cell of `a` counts for `a` and not for `b`.
///
/// Oracle: a fixture tree (`fixtures/observe/ls`), with the cells and runs counted by hand.
///
/// Bite: a scan of the whole project (it finds `d`); a scan of the working directory (it finds `e`).
#[test]
fn o2_ls_lists_experiments_under_experiments_and_the_paths_given() {
    let scratch = TempDir::new().unwrap();
    let project = scratch.path().join("project");
    copy_tree(&fixtures().join("ls"), &project);
    let work = project.join("work");

    let out = ls(&work, scratch.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let found = listed(&out);
    assert_eq!(
        found.keys().map(String::as_str).collect::<Vec<_>>(),
        ["a.toml", "b.toml"],
        "{}",
        text(&out.stdout)
    );
    assert_eq!(found["a.toml"], ("2".to_owned(), "0".to_owned()));
    assert_eq!(found["b.toml"], ("1".to_owned(), "0".to_owned()));

    let out = ls(&work, scratch.path(), &["../elsewhere"]);
    let found = listed(&out);
    assert_eq!(
        found.keys().map(String::as_str).collect::<Vec<_>>(),
        ["a.toml", "b.toml", "c.toml"]
    );
    let out = ls(&work, scratch.path(), &["../other/d.toml"]);
    assert!(listed(&out).contains_key("d.toml"), "{}", text(&out.stdout));
    assert!(!listed(&out).contains_key("c.toml"));

    seed_run_of_a(&scratch.path().join("store"));
    let found = listed(&ls(&work, scratch.path(), &[]));
    assert_eq!(found["a.toml"].1, "1", "the run matches a cell of a");
    assert_eq!(found["b.toml"].1, "0", "and does not match b");
}

/// Guards: O2 — `candler ls` lists a TOML file that is no experiment as `skipped` with the reason
/// the parser gives, never silently; with no project it looks at `./experiments/` of the working
/// directory and nothing else, and a missing `experiments/` is an empty listing with exit 0.
///
/// Oracle: a fixture tree whose `notes.toml` is not an experiment; hand-written expectations.
///
/// Bite: the skipped file dropped from the listing; the reason lost.
#[test]
fn o2_ls_skips_other_toml_with_its_reason_and_never_scans_the_cwd() {
    let scratch = TempDir::new().unwrap();
    let project = scratch.path().join("project");
    copy_tree(&fixtures().join("ls"), &project);
    let out = ls(&project.join("work"), scratch.path(), &[]);
    let stdout = text(&out.stdout);
    let skipped: Vec<Vec<&str>> = stdout
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cols| cols.get(1) == Some(&"skipped"))
        .collect();
    assert_eq!(skipped.len(), 1, "{stdout}");
    assert!(skipped[0][0].ends_with("notes.toml"));
    assert!(
        skipped[0].get(2).is_some_and(|reason| reason.len() > 10),
        "the reason is the parser's words: {:?}",
        skipped[0]
    );

    // No project above the working directory: only `./experiments/`.
    let lone = scratch.path().join("lone");
    copy_tree(
        &fixtures().join("ls").join("elsewhere"),
        &lone.join("experiments"),
    );
    copy_tree(&fixtures().join("ls").join("other"), &lone);
    let out = ls(&lone, scratch.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        listed(&out).keys().map(String::as_str).collect::<Vec<_>>(),
        ["c.toml"],
        "the working directory's own d.toml is not listed"
    );
    let empty = scratch.path().join("empty");
    fs::create_dir_all(&empty).unwrap();
    let out = ls(&empty, scratch.path(), &[]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty(), "{}", text(&out.stdout));
}

/// Guards: O3 — colour is on only for a terminal with `NO_COLOR` unset or empty: the rows of
/// (terminal or pipe) by (unset, set to a value, set empty), and a painter that is off returns its
/// text byte for byte. Oracle: no-color.org, written out as the table below. Bite: colour on a
/// pipe; `NO_COLOR` ignored; an escape byte from a painter that is off.
#[test]
fn o3_color_is_on_only_on_a_terminal_with_no_color_unset() {
    let table: [(bool, Option<&str>, bool); 6] = [
        (true, None, true),
        (true, Some("1"), false),
        (true, Some(""), true),
        (false, None, false),
        (false, Some("1"), false),
        (false, Some(""), false),
    ];
    for (terminal, no_color, expected) in table {
        assert_eq!(
            term::color_enabled(terminal, no_color.map(OsStr::new)),
            expected,
            "terminal {terminal}, NO_COLOR {no_color:?}"
        );
    }
    let off = term::Paint::new(false);
    for painted in [
        off.bold("a"),
        off.dim("a"),
        off.red("a"),
        off.green("a"),
        off.rewrite("a").trim_end().to_owned(),
    ] {
        assert!(!painted.contains('\x1b'), "{painted:?}");
    }
    assert_eq!(off.red("a"), "a");
    assert!(term::Paint::new(true).red("a").contains('\x1b'));
}

/// The job `id` of the fixture's event log.
const WATCHED: &str = "01890000-0000-7000-8000-0000000000a1";

/// A store with the job `id` in it: a record, and `events` as its event log when given.
fn job_in(store: &Path, id: &str, events: Option<&str>) -> JobDir {
    let layout = StoreLayout::new(store);
    Store::init(store).unwrap();
    let id: JobId = id.parse().unwrap();
    let record = JobRecord::builder()
        .id(id.clone()) // BORROW: the record owns its id
        .supervisor(SupervisorIdentity::new(1, ProcessStart::darwin(1, 0)).unwrap())
        .spec_digest(
            format!("sha256:{}", "0".repeat(64))
                .parse::<Digest>()
                .unwrap(),
        )
        .state(JobState::Ended)
        .build()
        .unwrap();
    let dir = JobDir::create(&layout, id, &record).unwrap();
    if let Some(log) = events {
        fs::write(dir.path().join("events.jsonl"), log).unwrap();
    } else {
        let events = JobEvents::open(&dir).unwrap();
        events.emit(None, EventPayload::job_started());
        events.emit(None, EventPayload::job_ended(JobEnd::Completed));
    }
    dir
}

/// `candler <args>` over `store`, with `extra` environment, stdout and stderr piped.
fn candler(store: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_candler"))
        .arg("--store")
        .arg(store)
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Guards: O3 — `candler watch <id>` with no flag prints each event of the job as one JSON line.
/// Oracle: a recorded event log
/// (`fixtures/observe/events.jsonl`); its lines, read as JSON. Bite: an event line that is not
/// JSON.
#[test]
fn o3_watch_prints_json_lines_by_default() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    let log = fs::read_to_string(fixtures().join("events.jsonl")).unwrap();
    job_in(&store, WATCHED, Some(&log));
    let expected: Vec<Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    {
        let args = vec!["watch", WATCHED];
        let out = candler(&store, &args, &[]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            text(&out.stderr)
        );
        let got: Vec<Value> = text(&out.stdout)
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(got, expected, "{args:?}");
    }
}

/// Guards: O3 — `candler watch <id> --live` on a pipe prints plain progress lines and no escape
/// byte anywhere, with `NO_COLOR` unset and set, on both streams. Oracle: a recorded event log (two runs started, both ended, four
/// outcomes planned and none seen) and a byte scan for 0x1b over everything the verb wrote. Bite:
/// ANSI on a pipe.
#[test]
fn o3_live_on_a_pipe_prints_plain_lines_and_no_escape_byte() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    let log = fs::read_to_string(fixtures().join("events.jsonl")).unwrap();
    job_in(&store, WATCHED, Some(&log));
    for env in [vec![], vec![("NO_COLOR", "1")]] {
        let out = candler(&store, &["watch", WATCHED, "--live"], &env);
        assert_eq!(out.status.code(), Some(0), "{env:?}: {}", text(&out.stderr));
        assert_eq!(
            text(&out.stdout),
            "progress runs 2/2 outcomes 0/4\n",
            "{env:?}"
        );
        for bytes in [&out.stdout, &out.stderr] {
            assert!(!bytes.contains(&0x1b), "an escape byte on a pipe: {env:?}");
        }
    }
}

/// Guards: O3 — `candler ps` prints each row's four fields as before and a fifth, last, with no
/// space in it: `experiment:` and the first 12 hex of the experiment digest for a job whose spec
/// file is a run spec, and `-` for a job with no spec file or one that is not a spec. Oracle: job
/// directories built by the test; the digest `experiment_of` gives for the spec it wrote, and the
/// four earlier fields as hand-written text. The `suite:` form needs the evaluate arm of
/// `JobSpecFile`, which `evaluate_body` adds, so it has no row here. Bite: a row with no fifth
/// field; the four earlier fields moved.
#[test]
fn o3_ps_shows_the_experiment_or_the_suite() {
    let world = world();
    world.set_source(Some("skills"));
    let models = Models::start(TOKEN);
    let out = resolve(&world, &models.url(), &[], Some(TOKEN));
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(
        matches!(
            serde_json::from_slice(&out.stdout),
            Ok(ResolutionReport::Resolved { .. })
        ),
        "a resolution report: {}",
        text(&out.stdout)
    );
    let resolution: Resolution = serde_json::from_slice(&out.stdout).unwrap();
    let file =
        ExperimentFile::from_toml_str(&fs::read_to_string(&world.experiment).unwrap()).unwrap();
    let spec = JobSpec {
        experiment: file.clone(),
        resolutions: vec![candler_core::runner::references::Resolved {
            tuple: Vec::new(),
            resolution: resolution.clone(),
        }],
        plans: Vec::new(),
        budget: file.budget().clone(),
        force: false,
        inputs: Vec::new(),
        evaluation_inputs: Vec::new(),
    };
    let digest = experiment_of(&file, &resolution).unwrap();
    let expected = format!("experiment:{}", &digest.hex()[..12]);

    let store = world.root.join("jobs-store");
    let run_job = "01890000-0000-7000-8000-0000000000b1";
    let bad_job = "01890000-0000-7000-8000-0000000000b2";
    let none_job = "01890000-0000-7000-8000-0000000000b3";
    let dir = job_in(&store, run_job, None);
    fs::write(
        dir.path().join(SPEC_FILE),
        serde_json::to_vec(&spec).unwrap(),
    )
    .unwrap();
    let dir = job_in(&store, bad_job, None);
    fs::write(dir.path().join(SPEC_FILE), "not a spec").unwrap();
    job_in(&store, none_job, None);

    let out = candler(&store, &["ps", "--format", "text"], &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let rows: Vec<Vec<String>> = text(&out.stdout)
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 3, "{}", text(&out.stdout));
    for (row, (id, what)) in rows.iter().zip([
        (run_job, expected.as_str()),
        (bad_job, "-"),
        (none_job, "-"),
    ]) {
        assert_eq!(row.len(), 5, "five fields: {row:?}");
        assert_eq!(row[0], id);
        assert!(row[1].starts_with("sha256:"), "{row:?}");
        assert_eq!(row[2], "ended (completed)");
        assert_eq!(row[3], "0/0");
        assert_eq!(row[4], what);
    }
    drop(models);
    world.remove();
}

/// Guards: O3 — a job `candler run` starts keeps `spec.json` in its directory once it has started,
/// and the file holds the secret by name only: a value planted in the caller's environment is in
/// no byte of it. Oracle: the secret's planted value and a byte search of the file the real
/// supervisor wrote. Bite: the supervisor writing the resolved environment, or a secrets map with
/// values, into the file.
#[test]
fn o3_launched_job_spec_json_holds_no_secret_value() {
    let world = world();
    let out = world.launch();
    assert!(out.status.success(), "{}", text(&out.stderr));
    let id = serde_json::from_slice::<JobStarted>(&out.stdout)
        .unwrap()
        .job;
    let dir = JobDir::open(&StoreLayout::new(&world.store()), &id).unwrap();
    let spec = dir.path().join(SPEC_FILE);
    until(
        &format!("a spec.json in {}", dir.path().display()),
        Duration::from_secs(60),
        || spec.is_file(),
    );
    let bytes = fs::read(&spec).unwrap();
    let body = text(&bytes);
    assert!(body.contains(SECRET_NAME), "the secret appears by name");
    assert!(
        !body.contains("fixture-token-0123456789"),
        "a secret value is in spec.json"
    );
    let parsed: Result<JobSpec, _> = serde_json::from_slice(&bytes);
    assert!(parsed.is_ok(), "spec.json is the spec the launcher sent");
    let events = dir.path().join("events.jsonl");
    let ended = poll(Duration::from_secs(90), || {
        fs::read_to_string(&events).is_ok_and(|log| log.contains("job.ended"))
            && !is_held(dir.path())
    });
    assert!(
        ended,
        "the job ends and releases its lock\n{}",
        world.calls()
    );
    world.remove();
}

/// Guards: O3 — `candler ps` shows `suite:<file name>` for a job whose spec file is an evaluate
/// spec, with white space in the name turned into `_`, in the same fifth field, and the four
/// earlier fields stay where they were. The jobs are planted job directories whose `spec.json`
/// is written by the test, not run jobs. Oracle: hand-written file names. Bite: the evaluate arm
/// showing `-`; the file name unmodified (a space splits the field).
#[test]
fn o3_ps_shows_the_suite_of_an_evaluate_job() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    let digest = format!("sha256:{}", "a".repeat(64))
        .parse::<Digest>()
        .unwrap();
    let spec = |suite: &str| EvaluateSpec {
        suite: suite.into(),
        suite_digest: digest.clone(), // BORROW: each spec owns its digest
        plugin_dirs: vec!["/plugins/pool".into()],
        env_root: "/envs".into(),
        selection: RunSelection::Glob("*".to_owned()),
        request_deadline_secs: None,
    };
    let plain = "01890000-0000-7000-8000-0000000000c1";
    let spaced = "01890000-0000-7000-8000-0000000000c2";
    for (id, suite) in [
        (plain, "/suites/ok.toml"),
        (spaced, "/suites/my suite.toml"),
    ] {
        let dir = job_in(&store, id, None);
        fs::write(
            dir.path().join(SPEC_FILE),
            serde_json::to_vec(&spec(suite)).unwrap(),
        )
        .unwrap();
    }
    let out = candler(&store, &["ps", "--format", "text"], &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let rows: Vec<Vec<String>> = text(&out.stdout)
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 2, "{}", text(&out.stdout));
    for (row, (id, what)) in rows
        .iter()
        .zip([(plain, "suite:ok.toml"), (spaced, "suite:my_suite.toml")])
    {
        assert_eq!(row.len(), 5, "five fields: {row:?}");
        assert_eq!(row[0], id);
        assert_eq!(row[2], "ended (completed)");
        assert_eq!(row[3], "0/0");
        assert_eq!(row[4], what);
    }
}

/// A job of `store` that has begun and not ended: its record and a log of `job.started`, written
/// by the job's own event sink. Its lock is free until a caller takes it.
fn started_job(store: &Path, id: &str) -> JobDir {
    let dir = job_in(store, id, Some(""));
    JobEvents::open(&dir)
        .unwrap()
        .emit(None, EventPayload::job_started());
    dir
}

/// Guards: O3 — `candler ps` over a store with a job it cannot read and a job it can prints a row
/// for each, then exits 2.
///
/// Oracle: the two ids the test made (a job directory with no record, and a job written by the
/// job's own sink) and the exit status of a refusal.
///
/// Bite: `ps` returns at the first row that fails (the readable job has no row), or exits 0.
#[test]
fn o3_ps_prints_every_row_then_exits_two() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    // The unreadable job sorts first, so that a listing that stops at it shows no other.
    let unreadable = "01890000-0000-7000-8000-0000000000d1";
    let readable = "01890000-0000-7000-8000-0000000000d2";
    job_in(&store, readable, None);
    fs::create_dir_all(store.join("jobs").join(unreadable)).unwrap();

    let out = candler(&store, &["ps", "--format", "text"], &[]);
    let stdout = text(&out.stdout);
    let rows: Vec<Vec<&str>> = stdout.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 2, "{stdout}{}", text(&out.stderr));
    assert_eq!(rows[0][0], unreadable);
    assert!(rows[0][2].starts_with("unreadable "), "{stdout}");
    assert_eq!(rows[1][0], readable);
    assert_eq!(rows[1][2], "ended (completed)");
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
}

/// Guards: O3 — `candler watch` of a job whose supervisor is gone recovers it and says so: the
/// last event it prints is the `job.ended` of the recovery, with the reason `failed`, and it exits
/// 0.
///
/// Oracle: a job that began and whose lock nothing holds; the `job.ended` line, read as JSON.
///
/// Bite: `follow` returns on a lost job without recovering it (the last event is `job.started`).
#[test]
fn o3_watch_recovers_a_lost_job() {
    let world = world();
    let store = world.root.join("jobs-store");
    started_job(&store, WATCHED);
    let path = format!("{}:/usr/bin:/bin", world.bin.display());

    let out = candler(&store, &["watch", WATCHED], &[("PATH", path.as_str())]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let events: Vec<Value> = text(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(events.first().unwrap()["kind"], "job.started", "{events:?}");
    let last = events.last().unwrap();
    assert_eq!(last["kind"], "job.ended", "{events:?}");
    assert_eq!(last["payload"]["reason"], "failed", "{events:?}");
    world.remove();
}

/// Guards: O3 — `candler watch` of a job whose log holds a line that is not an event exits 2 and
/// names the byte at which that line begins.
///
/// Oracle: the length of the log before the test appended the bad line.
///
/// Bite: the corrupt line reported in the reader's own words, with no such sentence.
#[test]
fn o3_watch_reports_a_corrupt_log_line() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    let dir = started_job(&store, WATCHED);
    let log = dir.path().join("events.jsonl");
    let offset = fs::metadata(&log).unwrap().len();
    let mut file = fs::OpenOptions::new().append(true).open(&log).unwrap();
    file.write_all(b"not an event\n").unwrap();

    let out = candler(&store, &["watch", WATCHED], &[]);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    let wanted = format!("the event log has a line that is not an event at byte {offset}");
    assert!(stderr.contains(&wanted), "{stderr}");
}

/// Guards: O3 — `candler watch` of a running job ends, exits 0 and writes nothing on stderr when
/// its output is closed, with JSON lines and with `--live`.
///
/// Oracle: a pipe whose read end is closed before the command starts, so that its first write
/// fails; a job that stays running because the test holds its lock as a supervisor does.
///
/// Bite: a broken pipe returned as a failure (exit 2 and a message), or the follow loop going on
/// after the output closed (the command does not end).
#[test]
fn o3_watch_ends_quietly_when_its_output_closes() {
    let scratch = TempDir::new().unwrap();
    let store = scratch.path().join("store");
    let dir = started_job(&store, WATCHED);
    let lock = fs::File::create(dir.path().join("lock")).unwrap();
    lock.lock().unwrap();

    for extra in [Vec::new(), vec!["--live"]] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let mut child = Command::new(env!("CARGO_BIN_EXE_candler"))
            .arg("--store")
            .arg(&store)
            .args(["watch", WATCHED])
            .args(&extra)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(writer)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let ended = poll(HANG, || child.try_wait().unwrap().is_some());
        if !ended {
            child.kill().unwrap();
        }
        let out = child.wait_with_output().unwrap();
        assert!(ended, "{extra:?}: watch goes on after its output closed");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{extra:?}: {}",
            text(&out.stderr)
        );
        assert_eq!(text(&out.stderr), "", "{extra:?}");
    }
}
