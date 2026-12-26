//! `candler ls`: lists the experiments of a project.
//!
//! Each experiment line is `<path>\t<cells>\t<runs>`, with the number of cells the file declares
//! and the number of sealed stored runs that match it. A skipped line is
//! `<path>\tskipped\t<reason>`.

use candler_core::ops::error::OpError;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use candler_core::ops::list_experiments::list_experiments;

use super::term::Paint;
use super::{Exit, OutputArgs, context, write_record};
use candler_schemas::listing::ListedExperiment;

/// The arguments of `candler ls`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// Files or directories to list besides the project's `experiments/` directory.
    pub paths: Vec<PathBuf>,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The line of an entry, without a trailing line feed.
fn line_of(entry: &ListedExperiment, paint: Paint) -> Option<String> {
    Some(match entry {
        ListedExperiment::Experiment { path, cells, runs } => {
            let runs = if *runs > 0 {
                paint.green(&runs.to_string())
            } else {
                runs.to_string()
            };
            format!("{path}\t{cells}\t{runs}")
        }
        ListedExperiment::Skipped { path, reason } => format!(
            "{path}\t{}\t{}",
            paint.dim("skipped"),
            reason.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
        _ => return None,
    })
}

/// Lists the experiments of the project and of the paths given.
///
/// # Errors
/// [`OpError::Failed`] when the configuration is unreadable or the output cannot be written.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let record = list_experiments(&context("ls", store)?, &args.paths).await?;
    let mut stdout = std::io::stdout().lock();
    if args.output.text() {
        let paint = Paint::detect();
        for entry in &record.experiments {
            if let Some(line) = line_of(entry, paint) {
                writeln!(stdout, "{line}").map_err(|e| OpError::failed("ls", e))?;
            }
        }
    } else {
        write_record("ls", &mut stdout, &record)?;
    }
    Ok(Exit::Success)
}
