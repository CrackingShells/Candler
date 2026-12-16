//! The real-Docker guard of the `OpenCode` stop script: the real `opencode` binary in the base
//! image is interrupted by the driver's stop script, and the export collected afterwards says so.
//!
//! The test builds the base image under the tag the control guard's `OpenCode` row uses and removes that image
//! by exact id when the build created it; it names its one container and docker removes it on exit.
#![cfg(test)]

use std::error::Error;
use std::path::Path;
use std::process::{Command, Stdio};
use std::str::FromStr as _;

use candler_harness::driver::HarnessDriver;
use candler_harness::reader::FrameIn;
use candler_harness::spec::{
    Action, Cell, CollectSpec, Observed, ObservedEnd, ProcessEnd, ProcessExit, Workspace,
};
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_schemas::primitives::FieldPath;
use candler_schemas::process::ExitStatus;
use candler_schemas::raw::{FrameData, RawFrame, RawRef, StreamName};
use candler_schemas::trace::{EndedBy, SessionId};
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::{Value, json};

use super::control_e2e::build_base_image;

// TRAIT_OBJECT: a test returns any error its steps raise; the error is only printed
type Res<T> = Result<T, Box<dyn Error>>;

/// The cell values of a run: the model, the permission mode and the prompt.
fn values() -> Res<Vec<ResolvedValue>> {
    [
        ("model.id", json!("claude-x")),
        ("model.endpoint", json!("https://api.example.test")),
        ("permission_mode", json!("bypassPermissions")),
        ("prompt.template", json!("Do {thing}")),
        ("prompt.values", json!({"thing": "it"})),
    ]
    .into_iter()
    .map(|(path, value)| {
        Ok(ResolvedValue::recorded(
            FieldPath::from_str(path)?,
            JsonValue::new(value)?,
        ))
    })
    .collect()
}

/// Guards: I22 — the stop interrupts a real run: the script finds the `serve` child by its whole
/// argument vector (a decoy process whose arguments hold the same words is not it), reads its port
/// and password, interrupts through the API, the run ends with exit 1 and an `aborted` error, and
/// the export collected afterwards says `interrupted`. The image is built by the guard, offline
/// from the layer cache or online, and needs no environment variable.
/// Oracle: the real `opencode` v2.2.7 binary and its export, read by the driver's readers; the
/// expectations are the recorded `interrupt_api` facts (exit 1, `aborted`, outcome `interrupted`).
/// Bite: a stop script that exits 0 without signalling the agent leaves the run alive, so the
/// harness's wait for the run ends with `subprocess.TimeoutExpired ... timed out after 30 seconds`
/// and the container exits non-zero.
#[test]
#[ignore = "needs Docker; run with --run-ignored only"]
fn opencode_real_binary_is_interrupted_by_the_stop_script() -> Res<()> {
    let driver = OpenCodeDriver::new();
    let built = build_base_image(
        &driver,
        "base-opencode",
        "candler-test-version-probe:opencode",
    );
    check(&driver, &run_in_container(&driver, &built.id)?)
}

/// Runs the harness script in a container of the image `image` and returns the JSON line it prints.
fn run_in_container(driver: &OpenCodeDriver, image: &str) -> Res<Value> {
    let values = values()?;
    let cell = Cell::new(&values);
    let workspace = Workspace::new(Path::new("."));
    let plan = driver.plan(&cell, &workspace)?;
    let run = plan.command;
    let prepared = plan.prepared;
    let config = String::from_utf8(prepared.files.first().ok_or("no config")?.contents.clone())?;
    let Some(Action::Exec(stop)) = driver.stop().pre_stop else {
        return Err("no pre-stop".into());
    };
    let observed_id: SessionId = "ses_placeholder".parse()?;
    let collect = driver
        .collect(&workspace, &Observed::new(vec![observed_id]))
        .iter()
        .find_map(|spec| {
            if let CollectSpec::Exec { spec, .. } = spec {
                Some(spec.argv().to_vec())
            } else {
                None
            }
        })
        .ok_or("no collect")?;
    // The harness inside the container: the run in the background, a decoy, the stop, the export.
    let harness = r#"
import json, os, subprocess, sys, time
env = os.environ
home = env["HOME"]
for name, sub in [("XDG_DATA_HOME", ".xdg/data"), ("XDG_CONFIG_HOME", ".xdg/config"),
                  ("XDG_CACHE_HOME", ".xdg/cache"), ("XDG_STATE_HOME", ".xdg/state")]:
    os.makedirs(home + "/" + sub, exist_ok=True)
    env[name] = home + "/" + sub
env["OPENCODE_DB"] = home + "/.xdg/data/oc.db"
os.makedirs(home + "/.xdg/config/opencode", exist_ok=True)
open(home + "/.xdg/config/opencode/opencode.json", "w").write(env["CFG"])
env["CANDLER_GATEWAY_URL"] = "http://dead.invalid"
env["CANDLER_GATEWAY_TOKEN"] = "placeholder"
os.chdir("/tmp")
out = open("/tmp/out.jsonl", "w")
run = subprocess.Popen(json.loads(env["RUN"]), stdout=out)
ends = time.monotonic() + 60
sid = None
while sid is None:
    first, newline, _ = open("/tmp/out.jsonl").read().partition("\n")
    if newline:
        sid = json.loads(first)["sessionID"]
    elif run.poll() is not None or time.monotonic() > ends:
        sys.exit("opencode printed no session id")
    else:
        time.sleep(0.1)
decoy = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(300)", "serve", "--stdio", "--port", "0"])
fill = lambda argv: [a.replace("{session_id}", sid) for a in argv]
stop_rc = subprocess.run(fill(json.loads(env["STOP"]))).returncode
run_rc = run.wait(timeout=30)
decoy.kill()
export = subprocess.run(fill(json.loads(env["COLLECT"]))[:-1] + [sid], capture_output=True, text=True)
print(json.dumps({"stop_rc": stop_rc, "run_rc": run_rc, "stdout": open("/tmp/out.jsonl").read(),
                  "export": export.stdout, "export_rc": export.returncode}))
"#;
    let name = format!("candler-opencode-driver-test-{}", std::process::id());
    let output = Command::new("docker")
        .args([
            "run",
            "--rm",
            "--name",
            &name,
            "--network",
            "none",
            "--read-only",
        ])
        .args(["--cap-drop", "ALL", "--security-opt", "no-new-privileges"])
        .args([
            "--pids-limit",
            "512",
            "--memory",
            "4g",
            "--user",
            "10001:10001",
        ])
        .args(["--tmpfs", "/tmp:rw,noexec,nosuid"])
        .args(["--tmpfs", "/home/agent:rw,uid=10001,gid=10001,mode=700"])
        .args(["-e", &format!("CFG={config}")])
        .args(["-e", &format!("RUN={}", serde_json::to_string(run.argv())?)])
        .args([
            "-e",
            &format!("STOP={}", serde_json::to_string(stop.argv())?),
        ])
        .args([
            "-e",
            &format!("COLLECT={}", serde_json::to_string(&collect)?),
        ])
        .args(["--entrypoint", "python3", image, "-I", "-c", harness])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The stop script prints the API's answer first; the harness's own line is the last.
    let printed = String::from_utf8(output.stdout)?;
    Ok(serde_json::from_str(
        printed.lines().last().ok_or("no output")?,
    )?)
}

/// Asserts what the harness script printed: the stop, the run's exit, the export, the live stream.
fn check(driver: &OpenCodeDriver, result: &Value) -> Res<()> {
    assert_eq!(
        result["stop_rc"], 0,
        "the stop script found the server child"
    );
    assert_eq!(result["run_rc"], 1, "an interrupt ends the run with exit 1");
    assert_eq!(result["export_rc"], 0);
    let export = result["export"].as_str().ok_or("no export")?;
    let document: Value = serde_json::from_str(export)?;
    assert_eq!(document["info"]["outcome"], "interrupted");
    let stdout = result["stdout"].as_str().ok_or("no stdout")?;
    let mut live = driver.live_reader().ok_or("no live reader")?;
    let stream: StreamName = "stdout".parse()?;
    for (index, line) in stdout.split_inclusive('\n').enumerate() {
        let frame = RawFrame::new(None, FrameData::from_bytes(line.as_bytes()));
        live.feed(FrameIn::new(
            RawRef::new(stream.clone(), u64::try_from(index)?),
            None,
            &frame,
        ))?; // BORROW: .clone() copies the name
    }
    let observed = live.observed();
    assert_eq!(observed.end, Some(ObservedEnd::Aborted));
    let export_stream: StreamName = "export".parse()?;
    let mut reader = driver
        .offline_reader(&export_stream, &[])
        .ok_or("no export reader")?;
    let frame = RawFrame::new(None, FrameData::from_bytes(export.as_bytes()));
    reader.feed(FrameIn::new(RawRef::new(export_stream, 0), None, &frame))?;
    let sessions = reader.finish()?;
    assert_eq!(
        sessions.first().map(|s| s.id().clone()),
        observed.session_ids.first().cloned()
    ); // BORROW: .clone() copies the id
    let exit = ProcessExit::new(ExitStatus::Code { code: 1 }, ProcessEnd::Exited, Vec::new());
    assert_eq!(
        driver.classify_end(&exit, &sessions, &observed),
        EndedBy::Unknown
    );
    Ok(())
}
