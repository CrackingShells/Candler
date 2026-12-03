//! The world `candler run` is tried in: a PATH-fake docker client that keeps a small daemon's
//! state in files beside it, a git repository holding the skills, a store, and one experiment
//! of one cell. No real container exists; the fake's call log is the record of what was asked.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// The fake docker client. Its state and log are found from the script's own path, because the
/// client gives its child no variable of the test. Every call is logged, one per line.
const FAKE: &str = r#"#!/bin/sh
here="${0%/*}"
st="$here/state"
mkdir -p "$st/c" "$st/n"
printf '%s\n' "$*" >> "$here/docker.log"
img_id="sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
layer="sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
# The labels of a call, one k=v per line, from its --label arguments.
labels_of() {
    want=0
    for a in "$@"; do
        if [ "$want" = 1 ]; then printf '%s\n' "$a"; want=0; fi
        if [ "$a" = "--label" ]; then want=1; fi
    done
}
json_labels() {
    first=1
    printf '{'
    while IFS= read -r l; do
        [ -z "$l" ] && continue
        k="${l%%=*}"; v="${l#*=}"
        [ "$first" = 1 ] || printf ','
        first=0
        printf '"%s":"%s"' "$k" "$v"
    done
    printf '}'
}
new_container() {
    id=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
    labels_of "$@" > "$st/c/$id.labels"
    echo running > "$st/c/$id.state"
    printf '%s' "$id" >> "$here/handed.log"; printf '\n' >> "$here/handed.log"
    NEW="$id"
}
inspect_container() {
    id="$1"
    if [ ! -f "$st/c/$id.state" ]; then
        echo "Error: No such container: $id" >&2
        exit 1
    fi
    s=$(cat "$st/c/$id.state")
    run=false; [ "$s" = running ] && run=true
    printf '{"Id":"%s","Created":"2024-01-01T00:00:00.000000000Z","Image":"%s","Config":{"Labels":%s},"State":{"Status":"%s","Running":%s,"ExitCode":0,"OOMKilled":false,"StartedAt":"2024-01-01T00:00:01.000000000Z","FinishedAt":"0001-01-01T00:00:00Z"}}\n' \
        "$id" "$img_id" "$(json_labels < "$st/c/$id.labels")" "$s" "$run"
}
last() { for a in "$@"; do l="$a"; done; printf '%s' "$l"; }
case "$1" in
image)
    printf '{"Id":"%s","RootFS":{"Layers":["%s"]},"Config":{"Labels":{"candler.cc_version":"2.1.311"}}}\n' "$img_id" "$layer"
    ;;
build)
    echo "$img_id"
    ;;
network)
    case "$2" in
    create)
        name=$(last "$@")
        internal=false
        for a in "$@"; do [ "$a" = "--internal" ] && internal=true; done
        echo "$internal" > "$st/n/$name.internal"
        labels_of "$@" > "$st/n/$name.labels"
        echo "$name"
        ;;
    inspect)
        name=$(last "$@")
        if [ ! -f "$st/n/$name.internal" ]; then
            echo "Error: No such network: $name" >&2
            exit 1
        fi
        printf '{"Name":"%s","Internal":%s,"Labels":%s}\n' "$name" "$(cat "$st/n/$name.internal")" "$(json_labels < "$st/n/$name.labels")"
        ;;
    rm)
        name=$(last "$@")
        rm -f "$st/n/$name.internal" "$st/n/$name.labels"
        echo "$name"
        ;;
    connect) ;;
    esac
    ;;
create)
    new_container "$@"
    # The host directory mounted at /work: the agent writes there.
    for a in "$@"; do
        case "$a" in
        type=bind,source=*,target=/work)
            w="${a#type=bind,source=}"
            printf '%s' "${w%,target=/work}" > "$st/c/$NEW.work"
            ;;
        esac
    done
    echo "$NEW"
    ;;
container)
    case "$2" in
    inspect)
        inspect_container "$(last "$@")"
        ;;
    ls)
        want=""
        for a in "$@"; do case "$a" in label=*) want="${a#label=}";; esac; done
        for f in "$st"/c/*.labels; do
            [ -f "$f" ] || continue
            id="${f##*/}"; id="${id%.labels}"
            [ -f "$st/c/$id.state" ] || continue
            if grep -qxF "$want" "$f"; then echo "$id"; fi
        done
        ;;
    stop)
        echo exited > "$st/c/$(last "$@").state"
        ;;
    rm)
        id=$(last "$@")
        rm -f "$st/c/$id.state" "$st/c/$id.labels"
        echo "$id"
        ;;
    esac
    ;;
start)
    case " $* " in
    *" -a "*)
        id=$(last "$@")
        if [ -f "$st/c/$id.work" ]; then
            if [ -d "$here/agent-files" ]; then
                cp -Rp "$here/agent-files/." "$(cat "$st/c/$id.work")/"
            else
                printf 'graded from the store\n' > "$(cat "$st/c/$id.work")/answer.txt"
            fi
        fi
        sleep 1
        echo exited > "$st/c/$(last "$@").state"
        ;;
    *) echo running > "$st/c/$(last "$@").state" ;;
    esac
    ;;
restart | kill)
    echo running > "$st/c/$(last "$@").state"
    ;;
stop)
    echo exited > "$st/c/$(last "$@").state"
    ;;
rm)
    id=$(last "$@")
    rm -f "$st/c/$id.state" "$st/c/$id.labels"
    echo "$id"
    ;;
exec)
    case " $* " in
    *" -i "*) cat > /dev/null ;;
    esac
    ;;
logs) ;;
inspect)
    # The start probe of a declared MCP server asks whether the container is still running.
    echo true
    ;;
run)
    case " $* " in
    *" --version "*) echo "2.1.311 (Claude Code)" ;;
    # The harness check: the control container that runs `claude doctor` prints a clean report.
    *" candler.role=control "*" claude doctor "*) cat "$here/doctor.out" ;;
    esac
    ;;
*)
    echo "UNHANDLED: $*" >> "$here/docker.log"
    echo "Error: unhandled" >&2
    exit 1
    ;;
esac
"#;

/// The file the fake agent writes at the top of its workspace when its container is started; a
/// suite names it `outputs/answer.txt`.
pub const AGENT_FILE: &str = "answer.txt";

/// The bytes the fake agent writes into [`AGENT_FILE`].
pub const AGENT_BYTES: &str = "graded from the store\n";

/// The one secret the experiment declares; its value is plain text of the characters a token has.
pub const SECRET_NAME: &str = "FIXTURE_TOKEN";

/// The directories of one trial.
pub struct World {
    /// The directory that holds all the others.
    pub root: PathBuf,
    /// A working directory unrelated to everything else in the world.
    pub work: PathBuf,
    /// The state home; the store is below it.
    pub state: PathBuf,
    /// The directory of the fake client, first on the path.
    pub bin: PathBuf,
    /// The path of the experiment file.
    pub experiment: PathBuf,
    /// The repository that holds the skill the experiment references.
    pub skills: PathBuf,
}

/// Runs `git` in `dir`, panicking when it fails.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.org")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.org")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// The commit `git rev-parse` names for `revision` in `dir`.
pub fn rev_parse(dir: &Path, revision: &str) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", revision])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(out.status.success(), "git rev-parse {revision} failed");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A fresh world: the fake client, a skills repository with one tagged commit, a one-cell
/// experiment, and a working directory that is none of them.
pub fn world() -> World {
    let root = std::env::temp_dir().join(format!(
        "candler-guard-run-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let bin = root.join("bin");
    let work = root.join("work");
    let state = root.join("state");
    let skills = root.join("skills");
    for dir in [&bin, &work, &state, &skills, &root.join("home")] {
        fs::create_dir_all(dir).unwrap();
    }
    let fake = bin.join("docker");
    fs::write(&fake, FAKE).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../candler-harness-claude-code/tests/fixtures/doctor/valid.txt"),
        bin.join("doctor.out"),
    )
    .unwrap();
    fs::write(bin.join("docker.log"), "").unwrap();
    fs::write(bin.join("handed.log"), "").unwrap();

    let skill = skills.join(".claude").join("skills").join("demo");
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "# demo\n").unwrap();
    git(&skills, &["init", "-q"]);
    git(&skills, &["add", "."]);
    git(&skills, &["commit", "-q", "-m", "skills"]);
    git(&skills, &["tag", "v1"]);

    let lock = work.join("env.lock");
    fs::write(&lock, "# no requirements\n").unwrap();
    let experiment = root.join("experiment.toml");
    let text = format!(
        r#"schema = "experiment/1"
replicates = 1
secrets = ["{SECRET_NAME}"]

[fixed]
permission_mode = "plan"
"model.endpoint" = "http://127.0.0.1:9"
"prompt.template" = "say hello"
"skills.demo" = {{ source = "{}", path = ".claude/skills/demo", tag = "v1" }}

[[factors]]
path = "model.id"
levels = ["fixture-model"]

[budget.per_run]
wall_s = 30

[harness]
name = "claude-code"
"#,
        skills.display(),
    );
    fs::write(&experiment, text).unwrap();
    World {
        root,
        work,
        state,
        bin,
        experiment,
        skills,
    }
}

impl World {
    /// The store the run uses: below the state home, as no project configuration names one.
    pub fn store(&self) -> PathBuf {
        self.state.join("candler").join("store")
    }

    /// How many runs of the store are sealed: those whose directory holds `run.done`.
    pub fn sealed_runs(&self) -> usize {
        fs::read_dir(self.store().join("runs")).map_or(0, |entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().join("run.done").is_file())
                .count()
        })
    }

    /// Panics unless at least `at_least` runs are sealed: a job that ended may have planned no
    /// cell at all, and a guard of what a run records must not pass on that.
    pub fn assert_sealed(&self, at_least: usize) {
        let sealed = self.sealed_runs();
        assert!(
            sealed >= at_least,
            "no run sealed: {sealed} sealed, {at_least} expected\ncalls:\n{}\nevents:\n{}",
            self.calls(),
            self.job_events()
        );
    }

    /// The events of every job of the store, as the supervisor wrote them.
    fn job_events(&self) -> String {
        let mut text = String::new();
        let Ok(jobs) = fs::read_dir(self.store().join("jobs")) else {
            return text;
        };
        for job in jobs.flatten() {
            if let Ok(events) = fs::read_to_string(job.path().join("events.jsonl")) {
                text.push_str(&events);
            }
        }
        text
    }

    /// What the fake client was asked, one call per line.
    pub fn calls(&self) -> String {
        fs::read_to_string(self.bin.join("docker.log")).unwrap()
    }

    /// The ids of the containers the fake client created, one per line.
    pub fn handed_out(&self) -> Vec<String> {
        fs::read_to_string(self.bin.join("handed.log"))
            .unwrap()
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// Runs `candler run` on the experiment from the unrelated working directory, with stdin
    /// closed, and returns once the launcher has exited.
    pub fn launch(&self) -> Output {
        self.launch_with(&[])
    }

    /// Runs `candler run` as [`World::launch`] does, with `extra` arguments after the experiment.
    pub fn launch_with(&self, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_candler"))
            .arg("run")
            .arg(&self.experiment)
            .args(extra)
            .arg("--set")
            .arg("isolation.build.lock=env.lock")
            .arg("--set")
            .arg(format!("model.token_secret={SECRET_NAME}"))
            .current_dir(&self.work)
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
            .env("HOME", self.root.join("home"))
            .env("XDG_STATE_HOME", &self.state)
            .env(SECRET_NAME, "fixture-token-0123456789")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    /// Replaces the source of the experiment's skill reference with `source`, which is written
    /// as the source of the reference; `None` leaves the reference with no source.
    pub fn set_source(&self, source: Option<&str>) {
        let text = fs::read_to_string(&self.experiment).unwrap();
        let written = format!("source = \"{}\", ", self.skills.display());
        assert!(text.contains(&written), "the experiment names its source");
        let line = source.map_or_else(String::new, |source| format!("source = \"{source}\", "));
        fs::write(&self.experiment, text.replace(&written, &line)).unwrap();
    }

    /// Removes the experiment's fixed reference at `skills.demo`: no skill is configured.
    pub fn drop_skill(&self) {
        let text = fs::read_to_string(&self.experiment).unwrap();
        let fixed = format!(
            "\"skills.demo\" = {{ source = \"{}\", path = \".claude/skills/demo\", tag = \"v1\" }}\n",
            self.skills.display()
        );
        assert!(text.contains(&fixed), "the experiment fixes its skill");
        fs::write(&self.experiment, text.replace(&fixed, "")).unwrap();
    }

    /// Replaces the experiment's fixed reference at `skills.demo` by the factor `skills.demo`
    /// with the table levels `levels` (TOML text).
    pub fn declare_skill_levels(&self, levels: &str) {
        let text = fs::read_to_string(&self.experiment).unwrap();
        let fixed = format!(
            "\"skills.demo\" = {{ source = \"{}\", path = \".claude/skills/demo\", tag = \"v1\" }}\n",
            self.skills.display()
        );
        assert!(text.contains(&fixed), "the experiment fixes its skill");
        let factor = format!("[[factors]]\npath = \"skills.demo\"\nlevels = {levels}\n\n");
        assert!(text.contains("[budget.per_run]"));
        fs::write(
            &self.experiment,
            text.replace(&fixed, "")
                .replace("[budget.per_run]", &format!("{factor}[budget.per_run]")),
        )
        .unwrap();
    }

    /// Makes a new commit in the skills repository and moves the tag `v1` to it; returns the
    /// commit `git rev-parse` names for the tag before and after.
    pub fn move_tag(&self) -> (String, String) {
        let before = rev_parse(&self.skills, "v1^{commit}");
        let skill = self.skills.join(".claude").join("skills").join("demo");
        fs::write(skill.join("SKILL.md"), "# moved\n").unwrap();
        git(&self.skills, &["commit", "-q", "-a", "-m", "moved"]);
        git(&self.skills, &["tag", "-f", "v1"]);
        (before, rev_parse(&self.skills, "v1^{commit}"))
    }

    /// Makes the fake agent leave exactly `files` in its workspace, as `(path, bytes)`, in place
    /// of the file it writes by default; no file at all when `files` is empty.
    pub fn agent_leaves(&self, files: &[(&str, &[u8])]) {
        let dir = self.bin.join("agent-files");
        fs::create_dir_all(&dir).unwrap();
        for (path, bytes) in files {
            let at = dir.join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, bytes).unwrap();
        }
    }

    /// Gives the file the fake agent leaves at `path` the execute bit; the fake's copy keeps the
    /// mode of the file as a real agent's workspace does.
    pub fn agent_leaves_executable(&self, path: &str) {
        let at = self.bin.join("agent-files").join(path);
        fs::set_permissions(at, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Makes a new commit in the skills repository and tags it `tag`, leaving the earlier tags
    /// where they are.
    pub fn tag_new_commit(&self, tag: &str) {
        let skill = self.skills.join(".claude").join("skills").join("demo");
        fs::write(skill.join("SKILL.md"), format!("# {tag}\n")).unwrap();
        git(&self.skills, &["commit", "-q", "-a", "-m", tag]);
        git(&self.skills, &["tag", tag]);
    }

    /// Removes the world's directory.
    pub fn remove(&self) {
        drop(fs::remove_dir_all(&self.root));
    }
}

impl Drop for World {
    /// Removes the world's directory, so a guard that fails leaves no world behind.
    fn drop(&mut self) {
        self.remove();
    }
}

/// Polls `done` every 50 ms until it holds or `limit` passes; returns whether it held.
pub fn wait_for(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Every process on the machine with its environment, as `ps eww` prints it: `pid command env…`.
pub fn ps_with_environment() -> String {
    let out = Command::new("ps")
        .args(["eww", "-ax", "-o", "pid=,command="])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The run keys the fake client saw in `candler.run=` labels: the markers of the agent runs.
pub fn run_keys(calls: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for word in calls.split_whitespace() {
        if let Some(key) = word.strip_prefix("candler.run=")
            && !keys.iter().any(|known| known == key)
        {
            keys.push(key.to_owned());
        }
    }
    keys
}
