//! The docker command line, as a test uses it: run a command, read what it printed, find an image,
//! make a job id of one's own.
//!
//! This file is one source for every test build that needs it. The core's `test_support` module
//! declares it, and the core's integration tests (`tests/it/support/gateway.rs`) include it by
//! `#[path]`. It uses no `crate::` path, so it compiles unchanged in each.

use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::process::{Command, Stdio};

use candler_schemas::primitives::JobId;

/// What a command printed and how it ended.
pub struct Ran {
    /// The exit code, or none when a signal ended the command.
    pub code: Option<i32>,
    /// Standard output, as text.
    pub out: String,
    /// Standard error, as text.
    pub err: String,
}

impl Ran {
    /// Whether the command exited with code 0.
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }

    /// Standard output of a command that must have succeeded.
    pub fn must(self, what: &str) -> String {
        assert!(
            self.ok(),
            "{what} failed (exit {:?}): {}",
            self.code,
            self.err.trim()
        );
        self.out
    }

    /// Both streams as one text.
    pub fn both(&self) -> String {
        format!("{}\n{}", self.out, self.err)
    }
}

/// The environment of the docker client: what it needs to find its daemon, and nothing else.
pub fn client_env() -> Vec<(String, String)> {
    [
        "PATH",
        "HOME",
        "DOCKER_HOST",
        "DOCKER_CONFIG",
        "DOCKER_CONTEXT",
    ]
    .into_iter()
    .filter_map(|key| {
        std::env::var(key)
            .ok()
            .map(|value| (String::from(key), value))
    })
    .collect()
}

/// Runs `program` with `args` and `stdin`, and waits for it.
pub fn run(program: &str, args: &[&str], stdin: &[u8]) -> Ran {
    let mut child = Command::new(program)
        .args(args)
        .env_clear()
        .envs(client_env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("`{program}` did not start (is it installed?): {error}"));
    if let Some(mut pipe) = child.stdin.take() {
        // A command that exits without reading its stdin closes the pipe; that is not an error.
        let _ = pipe.write_all(stdin);
    }
    let done = child.wait_with_output().expect("a command to finish");
    Ran {
        code: done.status.code(),
        out: String::from_utf8_lossy(&done.stdout).into_owned(),
        err: String::from_utf8_lossy(&done.stderr).into_owned(),
    }
}

/// Runs `docker` with `args` and returns what it printed.
pub fn docker(args: &[&str]) -> Ran {
    run("docker", args, &[])
}

/// 128 random bits as lowercase hex, from the operating system.
pub fn random_hex() -> String {
    let mut bytes = [0_u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .expect("random bytes");
    let mut text = String::with_capacity(32);
    for byte in bytes {
        write!(text, "{byte:02x}").expect("a string write");
    }
    text
}

/// A job id with random leading digits: the network name is made from them.
pub fn random_job() -> JobId {
    let hex = random_hex();
    let at = |from: usize, to: usize| hex.get(from..to).expect("32 hex digits");
    format!(
        "{}-{}-7{}-8{}-{}",
        at(0, 8),
        at(8, 12),
        at(12, 15),
        at(15, 18),
        at(18, 30)
    )
    .parse()
    .expect("a job id")
}

/// The id of the image `reference`, when docker holds it.
pub fn image_id(reference: &str) -> Option<String> {
    let found = docker(&["image", "inspect", "--format", "{{.Id}}", reference]);
    found.ok().then(|| found.out.trim().to_owned()) // BORROW: .to_owned() gives the id its own text
}

/// The fake `docker` script of the fixtures: it logs its arguments to `$FAKE_DOCKER_LOG` and
/// answers from `$FAKE_DOCKER_DIR/<verb>.out` and `<verb>.code`.
pub fn fake_docker() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/docker/fake-docker")
}
