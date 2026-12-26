//! `candler kill`: stops a job, or every job, after a confirmation.

use std::io::{self, BufRead, IsTerminal as _, Write};
use std::path::Path;

use candler_core::jobs::lost::JobLiveness;
use candler_core::ops::context::Outcome;
use candler_core::ops::error::OpError;
use candler_core::ops::kill::{kill, kill_targets};
use candler_schemas::listing::{KillReport, KillRow};
use candler_schemas::primitives::JobId;

use super::refusal::CliRefusal;
use super::{Exit, context, write_record};

/// The arguments of `candler kill`.
#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(flatten)]
    pub output: super::OutputArgs,
    /// The job to stop.
    #[arg(required_unless_present = "all", conflicts_with = "all")]
    pub id: Option<JobId>,
    /// Stop every running or lost job. not an experiment setting: it chooses which jobs the call
    /// stops.
    #[arg(long)]
    pub all: bool,
    /// Do not ask for confirmation. not an experiment setting: it answers the question the call
    /// would ask.
    #[arg(short = 'y', long = "yes", default_value_t = false)]
    pub yes: bool,
}

/// Whether the answer on `input` is `y` or `yes`; an empty answer, any other word and a closed
/// input are no.
#[must_use]
// TRAIT_OBJECT: the input is stdin, or a buffer in tests
pub fn confirm(input: &mut dyn BufRead) -> bool {
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => false,
        // BORROW: explicit .as_str() instead of Deref coercion
        Ok(_) => matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes"),
    }
}

/// Writes one line per job of `report`: what became of it.
///
/// # Errors
/// The write error of `out`.
// TRAIT_OBJECT: the output is stdout, or a buffer in tests
pub fn render_text(report: &KillReport, out: &mut dyn Write) -> io::Result<()> {
    for row in &report.jobs {
        match row {
            KillRow::LeftAlone { id, end } => {
                writeln!(
                    out,
                    "{id}: {} (left alone)",
                    JobLiveness::Ended(*end).word()
                )?;
            }
            KillRow::Stopped { id, end } => {
                writeln!(out, "{id}: {}", JobLiveness::Ended(*end).word())?;
            }
            KillRow::Recovered { id, containers } => {
                writeln!(out, "{id}: recovered ({containers} containers destroyed)")?;
            }
            KillRow::NotStopped { id, reason } => writeln!(out, "{id}: not stopped: {reason}")?,
            // A row of a kind this build does not know has no words.
            _ => return Err(io::Error::other("a row of an unknown kind")),
        }
    }
    Ok(())
}

/// Asks on `prompt` whether the jobs `names` are to be stopped, and reads the answer on `input`.
///
/// # Errors
/// [`OpError::Refused`] when the answer is not `y` or `yes`, or stdin is no terminal.
fn confirmed(
    names: &[String],
    // TRAIT_OBJECT: the input is stdin, or a buffer in tests
    input: &mut dyn BufRead,
    // TRAIT_OBJECT: the prompt is stderr, or a buffer in tests
    prompt: &mut dyn Write,
) -> Result<(), OpError> {
    let fail = |e: io::Error| OpError::failed("kill", e);
    // Off a terminal the question cannot be answered, so the verb is refused before any line of
    // the prompt is emitted.
    if !io::stdin().is_terminal() {
        return Err(OpError::refused_by(CliRefusal::KillNotConfirmed));
    }
    writeln!(prompt, "would stop: {}", names.join(" ")).map_err(fail)?;
    write!(prompt, "stop them? [y/N] ").map_err(fail)?;
    prompt.flush().map_err(fail)?;
    if !confirm(input) {
        return Err(OpError::refused_by(CliRefusal::KillNotConfirmed));
    }
    Ok(())
}

/// Runs the verb.
///
/// # Errors
/// [`OpError`] when the confirmation is refused or a job could not be stopped.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let context = context("kill", store)?;
    let names = kill_targets(&context, args.id.as_ref()).await?;
    if !args.yes {
        confirmed(&names, &mut io::stdin().lock(), &mut io::stderr().lock())?;
    }
    let Outcome { record, error } = kill(&context, &names).await?;
    let mut stdout = io::stdout().lock();
    if args.output.text() {
        render_text(&record, &mut stdout).map_err(|e| OpError::failed("kill", e))?;
    } else {
        write_record("kill", &mut stdout, &record)?;
    }
    error.map_or(Ok(Exit::Success), Err)
}
