//! `candler diff`: the outcomes of two evaluator versions, compared.

use candler_core::ops::diff::{DiffOptions, diff};
use candler_core::ops::error::OpError;
use candler_schemas::listing::DiffReport;
use std::path::PathBuf;

use super::{Exit, OutputArgs, context, write_record};
use crate::Cli;

/// The arguments of `candler diff`.
#[derive(Debug, clap::Args)]
pub struct DiffArgs {
    /// The base evaluator, as `id@version` or a bare version one evaluator holds. cannot be
    /// derived: which versions to compare is the question the caller asks of the store.
    #[arg(long)]
    pub from: String,
    /// The compared evaluator, as `id@version` or a bare version one evaluator holds. cannot be
    /// derived: which versions to compare is the question the caller asks of the store.
    #[arg(long)]
    pub to: String,
    /// An equivalence file naming the rows excused from the comparison. not an experiment
    /// setting: it is the caller's list of rows to excuse from this one comparison.
    #[arg(long)]
    pub equivalence: Option<PathBuf>,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// Compares the two versions and prints the report.
///
/// # Errors
/// The errors of the `diff` operation, and [`OpError::Failed`] when the report cannot be written.
pub async fn run(cli: &Cli, args: &DiffArgs) -> Result<Exit, OpError> {
    let mut options = DiffOptions::new(args.from.clone(), args.to.clone()); // BORROW: the options own their text
    options.equivalence.clone_from(&args.equivalence);
    let record = diff(&context("diff", cli.store.as_deref())?, &options).await?;
    if args.output.text() {
        println!("{}", render_text(&record));
    } else {
        write_record("diff", &mut std::io::stdout().lock(), &record)?;
    }
    if record.changed > 0 {
        Ok(Exit::Changed {
            count: usize::try_from(record.changed).unwrap_or(usize::MAX),
        })
    } else {
        Ok(Exit::Success)
    }
}

/// The report as plain lines: the counts, then each change and each uncompared expectation.
fn render_text(report: &DiffReport) -> String {
    let mut lines = vec![format!(
        "compared {} unchanged {} excused {} changed {}",
        report.compared, report.unchanged, report.excused, report.changed
    )];
    for change in &report.changes {
        lines.push(format!(
            "changed {} {} {}",
            change.class, change.run, change.expectation
        ));
    }
    for left_out in &report.uncompared {
        lines.push(format!(
            "uncompared {} {}",
            left_out.expectation, left_out.count
        ));
    }
    if let Some(equivalence) = report.equivalence.as_ref() {
        lines.push(format!(
            "equivalence {} {}",
            equivalence.sha256, equivalence.rows
        ));
    }
    lines.join("\n")
}
