//! `candler ingest`: raw trace directories into the store, one run per stream, or, with `--rules`,
//! legacy results folders under rules the caller supplies as a TOML file.

use candler_core::ops::error::OpError;
use std::path::{Path, PathBuf};

use candler_core::import::assemble::import;
use candler_core::import::raw::{RawIngestError, ingest_raw_with};
use candler_core::import::rules::{check_reader, load_rules};
use candler_core::import::streams::ReaderFactory;
use candler_core::store::Store;

use super::{Exit, context, write_record};
use crate::Cli;
use crate::drivers;
use candler_schemas::listing::{IngestReport, IngestReportTag, IngestSkipped};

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

/// Imports each results folder of `args.paths` into the store under the rules of `rules` and
/// prints `{"runs": n, "records": n}` for each.
async fn run_folders(cli: &Cli, args: &IngestArgs, rules: &Path) -> Result<Exit, OpError> {
    let context = context("import", cli.store.as_deref())?;
    let (loaded, harness) = load_rules(&context.cwd, rules)?;
    // BORROW: explicit .as_str()
    check_reader(&context.harnesses, harness.as_str()).map_err(|e| e.with_file(rules))?;
    let rules = loaded;
    let root = context.store_root("import").await?;
    let store = Store::init(root.as_path()).map_err(|e| OpError::failed("import", e))?; // BORROW: explicit .as_path()
    let factory: Box<ReaderFactory> = Box::new(|name| drivers::builtin().reader(name));
    for folder in &args.paths {
        let report = import(
            folder.as_path(), // BORROW: explicit .as_path()
            &rules,
            factory.as_ref(),
            &store,
        )
        .map_err(|e| OpError::failed("import", e))?;
        write_record(
            "import",
            &mut std::io::stdout().lock(),
            &IngestReport {
                schema: IngestReportTag,
                runs: report.runs,
                records: Some(report.outcomes),
                created: None,
                existing: None,
                skipped: None,
            },
        )?;
    }
    Ok(Exit::Success)
}

/// Ingests each raw trace directory of `args.paths` and prints one line summed over them.
async fn run_traces(cli: &Cli, args: &IngestArgs) -> Result<Exit, OpError> {
    let registry = drivers::builtin();
    for name in &registry.names() {
        check_reader(registry, name.as_str())?; // BORROW: explicit .as_str()
    }
    let root = context("ingest", cli.store.as_deref())?
        .store_root("ingest")
        .await?;
    let store = Store::init(root.as_path()).map_err(|e| OpError::failed("ingest", e))?; // BORROW: explicit .as_path()
    let (mut created, mut existing) = (0_u64, 0_u64);
    let mut skipped: Vec<IngestSkipped> = Vec::new();
    for path in &args.paths {
        let factory: Box<ReaderFactory> = Box::new(|name| registry.reader(name));
        let recognise = |sample: &[u8]| registry.recognise(sample);
        let offline = |harness: &str| registry.offline(harness);
        let report = ingest_raw_with(
            &store,
            path.as_path(), // BORROW: explicit .as_path()
            &recognise,
            factory.as_ref(),
            &offline,
        )
        .map_err(|error| {
            if matches!(
                error,
                RawIngestError::NoStream { .. }
                    | RawIngestError::Unreadable { .. }
                    | RawIngestError::RulesRequired { .. }
            ) {
                OpError::refused_by(error).with_file(path.as_path()) // BORROW: explicit .as_path()
            } else {
                OpError::failed("ingest", error)
            }
        })?;
        created = created.saturating_add(report.created);
        existing = existing.saturating_add(report.existing);
        skipped.extend(report.skipped.iter().map(|entry| IngestSkipped {
            path: entry.path.clone(),                 // BORROW: the record owns its text
            reason: entry.reason.as_str().to_owned(), // BORROW: the record owns its text
        }));
    }
    write_record(
        "ingest",
        &mut std::io::stdout().lock(),
        &IngestReport {
            schema: IngestReportTag,
            runs: created.saturating_add(existing),
            records: None,
            created: Some(created),
            existing: Some(existing),
            skipped: Some(skipped),
        },
    )?;
    Ok(Exit::Success)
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
    match args.rules.as_deref() {
        Some(rules) => run_folders(cli, args, rules).await,
        None => run_traces(cli, args).await,
    }
}
