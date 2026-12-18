//! What the core reads off a finished attempt: the files it produced, what the trace says it
//! spent, and what the reader made of its output.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use candler_harness::reader::{FrameIn, ReaderError, TraceReader};
use candler_harness::spec::{CollectSpec, CommandSpec, EnvValue, FileRoot, Framing, PreparedFile};
use candler_schemas::outcome::Finite;
use candler_schemas::raw::{Clock, RawRef, StreamName};
use candler_schemas::trace::{Event, EventKind, Session, SessionEvent, SessionId, UsageScope};
use regex::Regex;
use rustix::fs::{Mode, OFlags};
use serde_json::{Value, json};

use super::ends::TraceFacts;
use crate::frames::{FrameReader, FrameWriter, RawFileInfo};
use crate::isolation::docker::OUTPUT_LIMIT;
use crate::isolation::model::ContainerPlan;
use crate::isolation::{Isolation, IsolationError};
use crate::runner::Usage;
use crate::runner::evidence::{Inputs, OutputDigest};
use crate::store::blob::digest_of_file;
use crate::tree::{Links, Names, Walk};
use candler_schemas::primitives::Digest;

/// `events` with `kind` placed before the first event of the root session, read from the frame
/// `raw` of a stored stream; the root session's own events follow it, counted on by one. A trace
/// with no session is returned as it is.
#[must_use]
pub(crate) fn with_context_start(
    sessions: &[Session],
    mut events: Vec<SessionEvent>,
    raw: RawRef,
    kind: EventKind,
) -> Vec<SessionEvent> {
    let Some(root) = sessions.first() else {
        return events;
    };
    let id = root.id();
    for entry in &mut events {
        if entry.session == *id {
            entry.event.seq = entry.event.seq.saturating_add(1);
        }
    }
    events.insert(
        0,
        SessionEvent::new(id.clone(), Event::new(0, kind, raw)), // BORROW: the event owns its session id
    );
    events
}

/// The tokens and cost a trace reports.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub(crate) struct Spent {
    /// Input tokens, cache reads and writes excluded.
    pub input: u64,
    /// Output tokens.
    pub output: u64,
    /// The cost in US dollars, when the harness reports it.
    pub cost_usd: f64,
}

impl Spent {
    /// The usage the job's meter takes: input and output tokens, and the cost.
    #[must_use]
    pub(crate) const fn usage(&self) -> Usage {
        Usage {
            tokens: self.input.saturating_add(self.output),
            cost_usd: self.cost_usd,
        }
    }

    /// What the reader saw of the run, as the ends table reads it.
    #[must_use]
    pub(crate) const fn facts_tokens(&self) -> u64 {
        self.output
    }
}

/// One session's counts: its last running total, else the sum of its messages.
#[derive(Default)]
struct Counts {
    total: Option<Spent>,
    messages: Spent,
}

/// The tokens and cost of `events`. A session counts by its last running total when it reports
/// one, and by the sum of its per-message usage otherwise; sessions add up.
#[must_use]
pub(crate) fn spent(events: &[SessionEvent]) -> Spent {
    let mut sessions: Vec<(&SessionId, Counts)> = Vec::new();
    for entry in events {
        let EventKind::Usage {
            scope,
            input_tokens,
            output_tokens,
            cost_usd,
            ..
        } = &entry.event.kind
        else {
            continue;
        };
        let at = sessions
            .iter()
            .position(|(id, _)| **id == entry.session)
            .unwrap_or_else(|| {
                sessions.push((&entry.session, Counts::default()));
                sessions.len().saturating_sub(1)
            });
        let Some((_, counts)) = sessions.get_mut(at) else {
            continue;
        };
        let seen = Spent {
            input: *input_tokens,
            output: *output_tokens,
            cost_usd: cost_usd.map_or(0.0, Finite::get),
        };
        if matches!(scope, UsageScope::SessionTotal) {
            counts.total = Some(seen);
        } else {
            counts.messages = Spent {
                input: counts.messages.input.saturating_add(seen.input),
                output: counts.messages.output.saturating_add(seen.output),
                cost_usd: counts.messages.cost_usd + seen.cost_usd,
            };
        }
    }
    sessions
        .into_iter()
        .fold(Spent::default(), |sum, (_, counts)| {
            let one = counts.total.unwrap_or(counts.messages);
            Spent {
                input: sum.input.saturating_add(one.input),
                output: sum.output.saturating_add(one.output),
                cost_usd: sum.cost_usd + one.cost_usd,
            }
        })
}

/// The trace facts of a reader that finished with `sessions` ended as `ended_by`.
#[must_use]
pub(crate) const fn read_facts(
    ended_by: candler_schemas::trace::EndedBy,
    spent: &Spent,
) -> TraceFacts {
    TraceFacts::Read {
        ended_by,
        tokens: spent.facts_tokens(),
    }
}

/// What one collect command printed, under the stream name its spec gives.
#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct Collected {
    /// The stream the output is archived as.
    pub name: StreamName,
    /// The standard output of the command, or why it could not be had.
    pub output: Result<Vec<u8>, IsolationError>,
}

/// Runs each command the driver's collect specs name, inside the run's isolation, in order, and
/// returns what each printed. A failure is that command's own result, never raised: the others
/// still run. Specs that name files, or a command for the host, pick nothing here.
pub(crate) async fn collect_commands(
    isolation: &dyn Isolation, // TRAIT_OBJECT: the isolation is docker, or a fake in tests
    plan: &ContainerPlan,
    specs: &[CollectSpec],
) -> Vec<Collected> {
    let mut found = Vec::new();
    for spec in specs {
        if let CollectSpec::Exec { spec, name, .. } = spec {
            found.push(Collected {
                name: name.clone(), // BORROW: the result owns the stream name
                output: isolation.collect_exec(plan, spec).await.and_then(|ran| {
                    ran.into_stdout().map_err(|source| IsolationError::Docker {
                        detail: source.to_string(),
                    })
                }),
            });
        }
    }
    found
}

/// Reads a log the agent wrote in its home, from byte `from` on, without trusting the agent: the
/// path is opened without following a link, must be a regular file, and may hold at most
/// [`OUTPUT_LIMIT`] bytes, the most a client's output keeps. The agent controls the file, so a link
/// to a file of the host, a device or a pipe, and a file of any other length, are refused.
///
/// # Errors
/// [`io::ErrorKind::NotFound`] when there is no such file; any other error when the file is
/// refused or cannot be read.
pub(super) fn read_home_log(path: &Path, from: u64) -> io::Result<Vec<u8>> {
    // A pipe opens without waiting for a writer, and is refused below.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let mut file = fs::File::from(rustix::fs::open(path, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    let limit = u64::try_from(OUTPUT_LIMIT).unwrap_or(u64::MAX);
    file.seek(SeekFrom::Start(from))?;
    let mut bytes = Vec::new();
    // One byte more than the limit shows a file that is longer than it.
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    if from.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX)) > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("longer than {limit} bytes"),
        ));
    }
    Ok(bytes)
}

/// Reads each file of `home` the driver's collect specs name, in order, and returns what each
/// holds under its stream name. A file the run never wrote leaves nothing; one that is refused (a
/// link, not a regular file, too long) or cannot be read is that spec's own failed result. A spec
/// whose stream is `archived` is not read: the run already archived that stream.
#[must_use]
pub(crate) fn collect_home(
    home: &Path,
    specs: &[CollectSpec],
    archived: Option<&StreamName>,
) -> Vec<Collected> {
    let mut found = Vec::new();
    for spec in specs {
        if let CollectSpec::Home { path, name, .. } = spec
            && archived != Some(name)
        {
            match read_home_log(&home.join(path.as_str()), 0) {
                // BORROW: explicit .as_str()
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                read => found.push(Collected {
                    name: name.clone(), // BORROW: the result owns the stream name
                    output: read.map_err(|error| IsolationError::Plan {
                        detail: format!("cannot read {path} of the agent's home: {error}"),
                    }),
                }),
            }
        }
    }
    found
}

/// A stream stored as a raw file and read by a reader.
#[non_exhaustive]
pub(crate) struct StreamRead {
    /// The raw file the bytes were stored as.
    pub file: RawFileInfo,
    /// The identity the reader names in a trace header.
    pub reader: candler_schemas::primitives::NameVersion,
    /// The sessions and events the reader made of the stream.
    pub trace: Result<(Vec<Session>, Vec<SessionEvent>), ReaderError>,
}

/// Frames `bytes` as the stream `name` into `dir` the way `framing` says, and returns the file.
///
/// # Errors
/// The I/O error of writing the frame file.
pub(crate) fn store_stream(
    dir: &Path,
    name: &StreamName,
    framing: Framing,
    bytes: &[u8],
) -> io::Result<RawFileInfo> {
    let mut writer = FrameWriter::create(dir, name.clone(), framing, Clock::Unrecorded, None)?; // BORROW: the writer owns the stream name
    writer.write(bytes, None)?;
    writer.finish()
}

/// Stores `bytes` as the stream `name` in `dir`, then reads the stored frames, and only those,
/// with `reader`: what the reader makes is a function of the raw file.
///
/// # Errors
/// The I/O error of storing or reading back the frame file. A frame the reader cannot read is the
/// reader's own result in [`StreamRead::trace`].
pub(crate) fn read_stream(
    dir: &Path,
    name: &StreamName,
    bytes: &[u8],
    mut reader: Box<dyn TraceReader>, // TRAIT_OBJECT: the reader is the driver's
) -> io::Result<StreamRead> {
    let file = store_stream(dir, name, reader.framing(), bytes)?;
    let frames = FrameReader::open(&file.path).map_err(io::Error::other)?;
    let identity = reader.id();
    let mut events: Vec<SessionEvent> = Vec::new();
    let mut failure: Option<ReaderError> = None;
    for (index, frame) in frames.enumerate() {
        let frame = frame.map_err(io::Error::other)?;
        let at = RawRef::new(name.clone(), u64::try_from(index).unwrap_or(u64::MAX)); // BORROW: the reference owns the stream name
        match reader.feed(FrameIn::new(at, None, &frame)) {
            Ok(mut made) => events.append(&mut made),
            Err(error) => {
                failure = Some(error);
                break;
            }
        }
    }
    let trace = match failure {
        Some(error) => Err(error),
        None => reader.finish().map(|sessions| (sessions, events)),
    };
    Ok(StreamRead {
        file,
        reader: identity,
        trace,
    })
}

/// The name a prepared file's root is recorded under.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a root this core does not know is the workspace, as the writer takes it"
)]
const fn root_label(root: FileRoot) -> &'static str {
    match root {
        FileRoot::Home => "home",
        _ => "workspace",
    }
}

/// The record of what the driver resolved from the cell: the harness argv and the names of the
/// variables its overlay sets, and each prepared file with its contents (as text when it is
/// text) and the digest of its bytes. It holds no value of a variable and no secret: a secret in
/// the overlay is a name, and a driver's file refers to secrets by the name of a variable.
#[must_use]
pub(crate) fn resolved_record(
    command: &CommandSpec,
    files: &[PreparedFile],
    digests: &BTreeMap<String, Digest>,
) -> Vec<u8> {
    let env: Vec<Value> = command
        .env_overlay()
        .iter()
        .map(|entry| {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "a value that is not a literal is a secret reference, or one no kind names"
            )]
            let kind = match &entry.value {
                EnvValue::Literal(_) => "literal",
                _ => "secret",
            };
            json!({"name": entry.name, "kind": kind})
        })
        .collect();
    let files: Vec<Value> = files
        .iter()
        .map(|file| {
            let digest = digests.get(file.path.as_str()).map(ToString::to_string); // BORROW: explicit .as_str()
            json!({
                "path": file.path.as_str(), // BORROW: explicit .as_str()
                "root": root_label(file.root),
                "executable": file.executable,
                "sha256": digest,
                "text": std::str::from_utf8(&file.contents).ok(),
            })
        })
        .collect();
    let record = json!({
        "argv": command.argv(),
        "cwd": command.cwd().map(ToString::to_string),
        "env": env,
        "files": files,
    });
    // EXPLICIT: a JSON value always serialises
    let mut bytes = serde_json::to_vec(&record).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// The regular expression a glob stands for: `**/` is any directories, `**` anything, `*` anything
/// but a slash, `?` one character but a slash.
///
/// # Errors
/// The regex error when the pattern cannot be compiled.
pub(crate) fn glob_regex(glob: &str) -> Result<Regex, regex::Error> {
    let mut pattern = String::from("^");
    let mut chars = glob.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                if chars.peek() == Some(&'/') {
                    chars.next();
                    pattern.push_str("(?:.*/)?");
                } else {
                    pattern.push_str(".*");
                }
            }
            '*' => pattern.push_str("[^/]*"),
            '?' => pattern.push_str("[^/]"),
            other => pattern.push_str(&regex::escape(&other.to_string())),
        }
    }
    pattern.push('$');
    Regex::new(&pattern)
}

/// The files under `root` that the file specs pick, by relative path, each with its digest and
/// whether it has an execute bit. A spec whose glob starts with `!` leaves out what it matches.
/// Links are not followed. Command specs name streams the harness collects itself and pick no
/// file.
///
/// # Errors
/// An I/O error when the tree cannot be read, and an invalid-input error for a bad glob or a
/// path that is not text.
pub(crate) fn collect_files(root: &Path, specs: &[CollectSpec]) -> io::Result<Vec<OutputDigest>> {
    let bad = |error: regex::Error| io::Error::new(io::ErrorKind::InvalidInput, error.to_string());
    let mut keep: Vec<Regex> = Vec::new();
    let mut drop: Vec<Regex> = Vec::new();
    for spec in specs {
        if let CollectSpec::File { glob, .. } = spec {
            match glob.strip_prefix('!') {
                Some(rest) => drop.push(glob_regex(rest).map_err(bad)?),
                None => keep.push(glob_regex(glob).map_err(bad)?),
            }
        }
    }
    let mut found: Vec<OutputDigest> = Vec::new();
    for entry in Walk::new(Links::Skip, Names::Strict).list(root)?.entries() {
        let path = entry.rel.as_str();
        if keep.iter().any(|re| re.is_match(path)) && !drop.iter().any(|re| re.is_match(path)) {
            let digest = digest_of_file(&entry.abs).map_err(|e| io::Error::other(e.to_string()))?;
            let executable = fs::metadata(&entry.abs)?.permissions().mode() & 0o111 != 0;
            found.push(OutputDigest {
                path: path.to_owned(), // BORROW: the list owns its paths
                digest,
                executable,
            });
        }
    }
    Ok(found)
}

/// The files the run produced: [`collect_files`] without the mount point of any input. The mount
/// point of an input file is an empty file the host made in the workspace, so it is not an output.
///
/// # Errors
/// The errors of [`collect_files`].
pub(crate) fn collect_outputs(
    root: &Path,
    specs: &[CollectSpec],
    inputs: &Inputs,
) -> io::Result<Vec<OutputDigest>> {
    let mut found = collect_files(root, specs)?;
    found.retain(|out| inputs.digests.iter().all(|input| input.path != out.path));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_forms() {
        let all = glob_regex("**/*").expect("glob");
        assert!(all.is_match("a") && all.is_match("a/b/c.txt"));
        let hidden = glob_regex("**/.hidden/**").expect("glob");
        assert!(hidden.is_match("x/.hidden/s.json") && hidden.is_match(".hidden/s.json"));
        assert!(!hidden.is_match("x/hidden/s.json"));
        let top = glob_regex(".hidden/**").expect("glob");
        assert!(top.is_match(".hidden/a/b") && !top.is_match("x/.hidden/a"));
    }

    fn home_spec() -> CollectSpec {
        CollectSpec::home(
            ".candler/hooks.jsonl".parse().expect("a path"),
            "hooks".parse().expect("a stream"),
        )
    }

    fn log_in(home: &Path) -> std::path::PathBuf {
        fs::create_dir_all(home.join(".candler")).expect("a directory");
        home.join(".candler/hooks.jsonl")
    }

    /// Guards: the home's log is read as a regular file of a bounded length and nothing else.
    /// Oracle: the target of the link holds bytes a followed link would return.
    /// Bite: read with `fs::read`, or drop the length check.
    #[test]
    fn home_log_is_read_only_as_a_bounded_regular_file() {
        let home = tempfile::tempdir().expect("a home");
        let specs = [home_spec()];
        assert!(collect_home(home.path(), &specs, None).is_empty(), "no log");

        let log = log_in(home.path());
        fs::write(&log, b"{}\n").expect("a log");
        let read = collect_home(home.path(), &specs, None);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].output.as_ref().expect("read"), b"{}\n");
        assert!(collect_home(home.path(), &specs, Some(&read[0].name)).is_empty());

        fs::remove_file(&log).expect("remove");
        let target = home.path().join("target");
        fs::write(&target, b"host file").expect("a target");
        std::os::unix::fs::symlink(&target, &log).expect("a link");
        let read = collect_home(home.path(), &specs, None);
        assert!(read[0].output.is_err(), "a link is refused");

        fs::remove_file(&log).expect("remove");
        fs::write(&log, vec![b'x'; OUTPUT_LIMIT + 1]).expect("a long log");
        let read = collect_home(home.path(), &specs, None);
        assert!(read[0].output.is_err(), "a long log is refused");
        fs::write(&log, vec![b'x'; OUTPUT_LIMIT]).expect("a log at the limit");
        let read = collect_home(home.path(), &specs, None);
        assert_eq!(read[0].output.as_ref().expect("read").len(), OUTPUT_LIMIT);

        fs::remove_file(&log).expect("remove");
        fs::create_dir(&log).expect("a directory");
        let read = collect_home(home.path(), &specs, None);
        assert!(read[0].output.is_err(), "a directory is refused");
    }

    /// Guards: what a run stores of a tree under the file specs of each real driver is the files
    /// the agent wrote and no file the harness laid out: the skill tree of the harness, its plug-in
    /// tree and the workspace instruction file at the root go unstored, while a nested instruction
    /// file, a file next to the skills and the agent's own files are kept.
    /// Oracle: the tree written by hand, and the kept paths listed by hand.
    /// Bite: make `collect_files` ignore the `!` globs; the harness files are then stored.
    #[test]
    fn collect_files_keeps_the_agents_files_under_each_real_driver() {
        use candler_harness::driver::HarnessDriver as _;
        use candler_harness::spec::{Observed, Workspace};
        use candler_harness_claude_code::driver::ClaudeCodeDriver;
        use candler_harness_opencode::driver::OpenCodeDriver;

        let agent = ["notes.md", "outputs/answer.txt", "sub/AGENTS.md", "out.txt"];
        let cases: [(Vec<CollectSpec>, &[&str]); 2] = [
            (
                ClaudeCodeDriver::new()
                    .collect(&Workspace::new(Path::new("/work")), &Observed::default()),
                &[".claude/skills/s/SKILL.md", "CLAUDE.md"],
            ),
            (
                OpenCodeDriver::new()
                    .collect(&Workspace::new(Path::new("/work")), &Observed::default()),
                &[
                    ".opencode/skills/s/SKILL.md",
                    ".opencode/plugins/p.js",
                    "AGENTS.md",
                ],
            ),
        ];
        for (specs, harness) in cases {
            let root = tempfile::tempdir().expect("a workspace");
            for path in agent.iter().chain(harness) {
                let at = root.path().join(path);
                fs::create_dir_all(at.parent().expect("a parent")).expect("a directory");
                fs::write(at, "x\n").expect("a file");
            }
            let mut kept: Vec<String> = collect_files(root.path(), &specs)
                .expect("collected")
                .into_iter()
                .map(|file| file.path)
                .collect();
            kept.sort();
            let mut want: Vec<&str> = agent.to_vec();
            want.sort_unstable();
            assert_eq!(kept, want, "under {harness:?}");
        }
    }
}

#[cfg(test)]
mod outputs;
