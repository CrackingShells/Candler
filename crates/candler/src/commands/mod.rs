//! The verbs of the `candler` binary, one file each, and what they share.

pub mod analyze;
pub mod diff;
pub mod evaluate;
pub mod ingest;
pub mod inspect;
pub mod kill;
pub mod ls;
pub mod ps;
pub mod refusal;
pub mod resolve;
pub mod run;
pub mod show;
pub mod supervise;
pub mod term;
pub mod watch;

use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;

use candler_core::ops::context::Context;
use candler_core::ops::error::OpError;
use candler_core::supervise::EventSink;
use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::{FieldPath, RunKey};

use crate::drivers;

/// What this binary supplies to the core: its working directory, the `store` the command line
/// names, its drivers, itself as the supervisor, its build and a sink on stderr.
///
/// # Errors
/// [`OpError::Runtime`] when the working directory is unknown and [`OpError::Failed`] for `verb`
/// when the running executable is.
pub fn context(verb: &'static str, store: Option<&Path>) -> Result<Context, OpError> {
    let cwd = std::env::current_dir().map_err(|e| OpError::Runtime {
        detail: format!("cannot read the working directory: {e}"),
    })?;
    let exe = std::env::current_exe().map_err(|e| OpError::failed(verb, e))?;
    let mut context = Context::new(cwd, drivers::builtin().clone(), exe);
    context.store = store.map(PathBuf::from);
    context.eval_infra = supervise::eval_infra();
    // TRAIT_OBJECT: the core takes any sink
    context.sink = Arc::new(StderrSink);
    Ok(context)
}

/// The sink the supervisor reports to: one JSON line per event on stderr.
#[derive(Debug, Default, Clone, Copy)]
struct StderrSink;

impl EventSink for StderrSink {
    fn emit(&self, run: Option<&RunKey>, payload: EventPayload) {
        if let Ok(line) = serde_json::to_string(&payload) {
            match run {
                Some(run) => eprintln!("candler: event {run} {line}"),
                None => eprintln!("candler: event {line}"),
            }
        }
    }
}

/// Reads `PATH=VALUE` from the command line.
///
/// # Errors
/// The message of the argument parser when there is no `=` or what is before it is not a path.
fn parse_field(text: &str) -> Result<(FieldPath, String), String> {
    let Some((path, value)) = text.split_once('=') else {
        return Err("expected PATH=VALUE".to_owned()); // BORROW: the parser owns its message
    };
    let path = FieldPath::from_str(path).map_err(|e| e.to_string())?;
    Ok((path, value.to_owned())) // BORROW: the argument owns its value
}

/// The rendering a data verb prints when asked, in place of its JSON record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Rendering {
    /// The same record as lines for a person.
    Text,
}

/// The option every data verb shares: JSON is what a verb prints without it.
#[derive(Debug, Clone, Copy, Default, clap::Args)]
pub struct OutputArgs {
    /// Print the output as text instead of its JSON record; a refusal is written as text too (on
    /// a verb with no data to print, only the refusal changes). not an experiment setting: it is
    /// how the output is read.
    #[arg(long, value_enum)]
    pub format: Option<Rendering>,
}

impl OutputArgs {
    /// Whether the text rendering was asked for.
    #[must_use]
    pub const fn text(self) -> bool {
        self.format.is_some()
    }
}

/// Writes `record` as one JSON document and a line feed.
///
/// # Errors
/// [`OpError::Failed`] when the record cannot be serialised or `out` cannot be written.
pub fn write_record<T: serde::Serialize>(
    verb: &'static str,
    // TRAIT_OBJECT: the output is stdout, or a buffer in tests
    out: &mut dyn std::io::Write,
    record: &T,
) -> Result<(), OpError> {
    let text = serde_json::to_string(record).map_err(|e| OpError::failed(verb, e))?;
    writeln!(out, "{text}").map_err(|e| OpError::failed(verb, e))
}

/// How a verb that did not fail ended; `main` maps it to the exit code. A change found by `diff`
/// is an `Exit`, never a [`OpError`], so that it never travels through `?` to stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Exit {
    /// The verb did its work and found nothing to report: exit 0.
    Success,
    /// `diff` found `count` changed rows: exit 1.
    Changed {
        /// How many differences it found.
        count: usize,
    },
}

/// The exit codes of the binary, each with what it means. `--help` prints them and the contract
/// index lists them.
pub const EXIT_CODES: [(u8, &str); 3] = [
    (0, "the verb did its work and found nothing to report"),
    (1, "`diff` found changed rows"),
    (2, "the verb was refused or failed"),
];

/// The `--help` text that closes the command line's help: one line per exit code.
#[must_use]
pub fn exit_help() -> String {
    let lines: Vec<String> = EXIT_CODES
        .iter()
        .map(|(code, meaning)| format!("  {code}  {meaning}"))
        .collect();
    format!("Exit codes:\n{}", lines.join("\n"))
}

#[cfg(test)]
mod exit_codes_tests {
    use candler_core::ops::error::OpError;

    use super::{EXIT_CODES, Exit};

    /// Guards: the binary's one exit mapping is the `EXIT_CODES` table, so `--help` and the
    /// contract index never say another code than the process returns.
    /// Oracle: the table's own rows, read by position.
    #[test]
    fn the_status_mapping_reads_the_exit_code_table() {
        let failure: Result<Exit, OpError> = Err(OpError::Runtime {
            detail: "trouble".to_owned(),
        });
        let seen = [
            crate::status(&Ok(Exit::Success)),
            crate::status(&Ok(Exit::Changed { count: 1 })),
            crate::status(&failure),
        ];
        assert_eq!(EXIT_CODES.len(), seen.len(), "every row has a case");
        for (row, status) in EXIT_CODES.iter().zip(seen) {
            assert_eq!(row.0, status, "{}", row.1);
        }
    }
}
