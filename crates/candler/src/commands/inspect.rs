//! `candler inspect`: parses the target, asks the core for the run or the job it names, and prints
//! the record, its text rendering or the run's transcript.

use candler_core::ops::error::OpError;
use candler_core::ops::inspect::{Inspected, inspect, transcript};
use std::io::Write as _;

use candler_core::trace::TranscriptForm;
use candler_schemas::inspect::{InspectJob, InspectRun};
use serde_json::Value;

use super::{Exit, OutputArgs, context, write_record};
use crate::Cli;

/// The arguments of `candler inspect`.
#[derive(Debug, clap::Args)]
pub struct InspectArgs {
    /// A run directory, a prefix of a run key, or a job id. cannot be derived: it names what to look at.
    pub target: String,
    /// Print the run's stored trace, one event per line, instead of its record: each event as
    /// stored with JSON, one line of text per event with `--format text`. cannot be derived: it
    /// names what to show of the run, which no format or target says.
    #[arg(long)]
    pub transcript: bool,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The run record as lines: the run, its seal, what it measured and each outcome.
fn text_of_run(run: &InspectRun) -> String {
    let mut lines = vec![format!("run {}", run.run), format!("sealed {}", run.sealed)];
    for (path, value) in run
        .mcp
        .iter()
        .chain(run.instructions.iter())
        .chain(run.hooks.iter())
        .chain(run.provenance.iter())
        .chain(run.measured.iter())
    {
        lines.push(format!("{path}\t{value}"));
    }
    for outcome in &run.outcomes {
        let word =
            |value: &Option<Value>| value.as_ref().map_or_else(String::new, ToString::to_string);
        lines.push(format!(
            "outcome {} {} {}",
            word(&outcome.evaluator),
            word(&outcome.expectation),
            word(&outcome.status)
        ));
    }
    lines.join("\n")
}

/// The job record as lines: the job, its state, each run's outcome counts and what it spent.
fn text_of_job(job: &InspectJob) -> String {
    let mut lines = vec![format!("job {} {}", job.id, job.state)];
    for run in &job.runs {
        let counts: Vec<String> = run
            .outcomes
            .iter()
            .map(|(status, count)| format!("{status}={count}"))
            .collect();
        lines.push(format!("run {} {}", run.key, counts.join(" ")));
    }
    lines.push(format!(
        "spent {} usd over {} run(s), {} without a total",
        job.spent.cost_usd, job.spent.runs_counted, job.spent.runs_without_total
    ));
    lines.join("\n")
}

/// Prints what the store holds of the run, or the job, that the target names.
///
/// # Errors
/// Returns the errors of [`inspect`] and [`transcript`], and [`OpError::Failed`] when the output
/// cannot be written.
pub async fn run(cli: &Cli, args: &InspectArgs) -> Result<Exit, OpError> {
    let context = context("inspect", cli.store.as_deref())?;
    let target = args.target.as_str(); // BORROW: explicit .as_str()
    let mut stdout = std::io::stdout().lock();
    if args.transcript {
        let form = if args.output.text() {
            TranscriptForm::Text
        } else {
            TranscriptForm::Json
        };
        for line in transcript(&context, target, form).await? {
            writeln!(stdout, "{line}").map_err(|e| OpError::failed("inspect", e))?;
        }
        return Ok(Exit::Success);
    }
    match inspect(&context, target).await? {
        Inspected::Run(record) if args.output.text() => println!("{}", text_of_run(&record)),
        Inspected::Run(record) => write_record("inspect", &mut stdout, &record)?,
        Inspected::Job(record) if args.output.text() => println!("{}", text_of_job(&record)),
        Inspected::Job(record) => write_record("inspect", &mut stdout, &record)?,
    }
    Ok(Exit::Success)
}
