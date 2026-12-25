//! `candler watch`: follows the events of a job, one JSON document per line by default, or the
//! progress of the job with `--live` or `--format text`.

use std::io::{self, IsTerminal as _, Write};
use std::path::Path;

use candler_core::jobs::events::Progress;
use candler_core::ops::error::OpError;
use candler_core::ops::events::events;
use candler_schemas::execution::{Envelope, EventPayload};
use candler_schemas::primitives::JobId;

use super::term::Paint;
use super::{Exit, OutputArgs, context};

/// The arguments of `candler watch`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// The job to follow.
    pub id: JobId,
    /// Show the progress of the job instead of its events: one line rewritten on a terminal, one
    /// line per change on a pipe. not an experiment setting: it is how the output is drawn.
    #[arg(long)]
    pub live: bool,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The progress line: `progress runs <ended>/<started> outcomes <n>`, with `/<planned>` after the
/// count when the job planned its outcomes.
fn progress_line(progress: &Progress) -> String {
    let outcomes = progress.planned().map_or_else(
        || progress.outcomes().to_string(),
        |planned| format!("{}/{planned}", progress.outcomes()),
    );
    format!(
        "progress runs {}/{} outcomes {outcomes}",
        progress.ended().len(),
        progress.started().len()
    )
}

/// How the events are shown.
enum Mode {
    /// One JSON document per line.
    Json,
    /// The progress line, redrawn on a terminal.
    Live {
        progress: Progress,
        shown: Option<String>,
        terminal: bool,
    },
}

/// Prints a batch of events and says whether the output is still open. A closed output ends the
/// printing without an error.
// TRAIT_OBJECT: the output is stdout, or a buffer in tests
fn print(batch: &[Envelope], out: &mut dyn Write, mode: &mut Mode) -> Result<bool, OpError> {
    let written = match mode {
        Mode::Json => {
            for envelope in batch {
                let line =
                    serde_json::to_string(envelope).map_err(|e| OpError::failed("watch", e))?;
                if let Err(error) = writeln!(out, "{line}").and_then(|()| out.flush()) {
                    return closed(error);
                }
            }
            Ok(())
        }
        Mode::Live {
            progress,
            shown,
            terminal,
        } => {
            progress.extend(batch);
            let line = progress_line(progress);
            if shown.as_deref() == Some(line.as_str()) {
                return Ok(true);
            }
            let written = if *terminal {
                // A terminal gets one line, rewritten in place and ended once the job has.
                let ended = batch
                    .iter()
                    .any(|envelope| matches!(envelope.event(), EventPayload::JobEnded { .. }));
                let paint = Paint::detect();
                write!(out, "{}", paint.rewrite(&line))
                    .and_then(|()| if ended { writeln!(out) } else { Ok(()) })
            } else {
                writeln!(out, "{line}")
            };
            *shown = Some(line);
            written.and_then(|()| out.flush())
        }
    };
    written.map_or_else(closed, |()| Ok(true))
}

/// What a failed write means: a closed output says so, anything else is the verb's failure.
fn closed(error: io::Error) -> Result<bool, OpError> {
    if error.kind() == io::ErrorKind::BrokenPipe {
        Ok(false)
    } else {
        Err(OpError::failed("watch", error))
    }
}

/// Runs the verb: prints the events of the job as they are appended, until it ends, is found lost
/// and is recovered, or the output closes.
///
/// # Errors
/// [`OpError`] when the events cannot be followed.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let mut stdout = io::stdout().lock();
    let mut mode = if args.live || args.output.text() {
        Mode::Live {
            progress: Progress::default(),
            shown: None,
            terminal: io::stdout().is_terminal(),
        }
    } else {
        Mode::Json
    };
    let mut events = events(&context("watch", store)?, &args.id, true).await?;
    while let Some(batch) = events.next().await? {
        if !print(&batch, &mut stdout, &mut mode)? {
            break;
        }
    }
    Ok(Exit::Success)
}
