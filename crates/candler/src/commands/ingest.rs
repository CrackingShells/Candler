//! `candler ingest`: raw trace directories into the store, one run per stream, or, with `--rules`,
//! legacy results folders under rules the caller supplies as a TOML file.

use std::path::PathBuf;

use candler_core::ops::error::OpError;
use candler_core::ops::ingest::ingest;

use super::{Exit, context, write_record};
use crate::Cli;

/// The arguments of `candler ingest`.
#[derive(Debug, clap::Args)]
pub struct IngestArgs {
    #[command(flatten)]
    pub output: super::OutputArgs,
    /// A raw trace directory, or a results folder when `--rules` is given.
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,
    /// The TOML file that holds the import rules, which makes each path a results folder. cannot be
    /// derived: how a legacy folder maps to runs is the importer's input, written by whoever owns
    /// the results.
    #[arg(long)]
    pub rules: Option<PathBuf>,
}

/// Ingests the paths of `args` into the store and prints what it did.
///
/// Without `--rules` each path is a raw trace directory, and the verb prints
/// `{"runs": n, "created": c, "existing": e, "skipped": [...]}` summed over the paths. With
/// `--rules` each path is a legacy results folder and the verb prints `{"runs": n, "records": n}`
/// once per path.
///
/// # Errors
/// Returns [`OpError::Refused`] for a rules file that cannot be read or does not hold, naming
/// the field, and for a harness without a reader; a coded refusal for a path that holds no stream
/// or cannot be read; and [`OpError::Failed`] when the store or the ingest fails.
pub async fn run(cli: &Cli, args: &IngestArgs) -> Result<Exit, OpError> {
    let rules = args.rules.as_deref();
    let verb = if rules.is_some() { "import" } else { "ingest" };
    let context = context(verb, cli.store.as_deref())?;
    let outcome = ingest(&context, &args.paths, rules).await?;
    let mut stdout = std::io::stdout().lock();
    for report in &outcome.record {
        write_record(verb, &mut stdout, report)?;
    }
    outcome.error.map_or(Ok(Exit::Success), Err)
}
