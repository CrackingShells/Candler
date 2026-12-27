//! `ingest`: raw trace directories, or legacy results folders under import rules, into the store.

use std::path::{Path, PathBuf};

use candler_schemas::listing::{IngestReport, IngestReportTag, IngestSkipped};

use super::context::{Context, Outcome};
use super::error::OpError;
use crate::import::assemble::import;
use crate::import::raw::{RawIngestError, ingest_raw_with};
use crate::import::rules::{check_reader, load_rules};
use crate::import::streams::ReaderFactory;
use crate::runner::harnesses::Harnesses;
use crate::store::Store;

/// The verb the failures of raw traces name.
const VERB: &str = "ingest";

/// The verb the failures of results folders name.
const FOLDER_VERB: &str = "import";

/// Ingests `paths` into the store of `context`, creating the store when there is none.
///
/// Without `rules` each path is a raw trace directory and the answer is one report summed over
/// them. With `rules`, the TOML file that holds the import rules, each path is a legacy results
/// folder and the answer is one report per folder; a folder that fails ends the call, and the
/// outcome carries the failure with the reports of the folders before it. Relative paths are
/// relative to the context's working directory.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::ingest::ingest;
/// use std::path::PathBuf;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let paths = [PathBuf::from("traces/session-1")];
/// let rules = None; // a rules file imports legacy results folders
/// let outcome = ingest(context, &paths, rules).await?;
/// println!("{}", serde_json::to_string(&outcome.record)?);
/// // what failed comes beside the record of what was done
/// if let Some(error) = outcome.error {
///     return Err(error.into());
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] for a rules file that cannot be read or does not hold, for a harness without
/// a reader, and for a path that holds no stream or cannot be read; the errors of
/// [`Context::store_root`]; and [`OpError::Failed`] when the store or the ingest fails.
pub async fn ingest(
    context: &Context,
    paths: &[PathBuf],
    rules: Option<&Path>,
) -> Result<Outcome<Vec<IngestReport>>, OpError> {
    match rules {
        Some(rules) => folders(context, paths, rules).await,
        None => traces(context, paths).await.map(|report| Outcome {
            record: vec![report],
            error: None,
        }),
    }
}

/// The reports of the results folders, read under the rules of the file `rules`.
async fn folders(
    context: &Context,
    paths: &[PathBuf],
    rules: &Path,
) -> Result<Outcome<Vec<IngestReport>>, OpError> {
    let (loaded, harness) = load_rules(&context.cwd, rules)?;
    // BORROW: explicit .as_str()
    check_reader(&context.harnesses, harness.as_str()).map_err(|e| e.with_file(rules))?;
    let root = context.store_root(FOLDER_VERB).await?;
    let store = Store::init(&root).map_err(|e| OpError::failed(FOLDER_VERB, e))?;
    let readers = readers_of(&context.harnesses);
    let mut outcome = Outcome {
        record: Vec::new(),
        error: None,
    };
    for folder in paths {
        match import(&context.cwd.join(folder), &loaded, readers.as_ref(), &store) {
            Ok(report) => outcome.record.push(IngestReport {
                schema: IngestReportTag,
                runs: report.runs,
                records: Some(report.outcomes),
                created: None,
                existing: None,
                skipped: None,
            }),
            Err(error) => {
                let error = error.named_as_given(&context.cwd, folder);
                outcome.error = Some(OpError::failed(FOLDER_VERB, error));
                break;
            }
        }
    }
    Ok(outcome)
}

/// The readers of `harnesses`, as an import takes them: a factory that borrows nothing.
fn readers_of(harnesses: &Harnesses) -> Box<ReaderFactory> {
    let harnesses = harnesses.clone(); // BORROW: the factory owns its registry
    Box::new(move |name| harnesses.reader(name))
}

/// The one report of the raw trace directories.
async fn traces(context: &Context, paths: &[PathBuf]) -> Result<IngestReport, OpError> {
    let harnesses = &context.harnesses;
    for name in &harnesses.names() {
        check_reader(harnesses, name.as_str())?; // BORROW: explicit .as_str()
    }
    let root = context.store_root(VERB).await?;
    let store = Store::init(&root).map_err(|e| OpError::failed(VERB, e))?;
    let readers = readers_of(harnesses);
    // The library takes all three as closures that borrow nothing: each owns a registry.
    let sniffing = harnesses.clone(); // BORROW: the closure owns its registry
    let recognise = move |sample: &[u8]| sniffing.recognise(sample);
    let collecting = harnesses.clone(); // BORROW: the closure owns its registry
    let offline = move |harness: &str| collecting.offline(harness);
    let (mut created, mut existing) = (0_u64, 0_u64);
    let mut skipped: Vec<IngestSkipped> = Vec::new();
    for path in paths {
        let at = context.cwd.join(path);
        let report = ingest_raw_with(&store, &at, &recognise, readers.as_ref(), &offline).map_err(
            |error| {
                let error = error.named_as_given(&context.cwd, path);
                if matches!(
                    error,
                    RawIngestError::NoStream { .. }
                        | RawIngestError::Unreadable { .. }
                        | RawIngestError::RulesRequired { .. }
                ) {
                    OpError::refused_by(error).with_file(path)
                } else {
                    OpError::failed(VERB, error)
                }
            },
        )?;
        created = created.saturating_add(report.created);
        existing = existing.saturating_add(report.existing);
        skipped.extend(report.skipped.iter().map(|entry| IngestSkipped {
            path: entry.path.clone(),                 // BORROW: the record owns its text
            reason: entry.reason.as_str().to_owned(), // BORROW: the record owns its text
        }));
    }
    Ok(IngestReport {
        schema: IngestReportTag,
        runs: created.saturating_add(existing),
        records: None,
        created: Some(created),
        existing: Some(existing),
        skipped: Some(skipped),
    })
}
