//! `candler resolve`: resolves an experiment and prints every value with its source.
//!
//! The work is the operation's ([`candler_core::ops::resolve`]); this file reads the arguments
//! and prints: the document, or one line per value or per failure.

use candler_core::experiment::request::ExperimentRequest;
use candler_core::ops::context::Outcome;
use candler_core::ops::error::OpError;
use candler_core::ops::resolve::resolve;
use candler_schemas::listing::ResolutionReport;
use candler_schemas::primitives::FieldPath;
use candler_schemas::values::{ResolvedValue, SourceEntry, ValueSource};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::term::Paint;
use super::{Exit, OutputArgs, context, parse_field};

/// The arguments of `candler resolve`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// The experiment file.
    pub experiment: PathBuf,
    /// A value that replaces the file's: `PATH=VALUE`, the value read as JSON when it is JSON
    /// and as text otherwise. Repeatable. cannot be derived: an override is what the caller types.
    #[arg(long = "set", value_name = "PATH=VALUE", value_parser = parse_field)]
    pub fields: Vec<(FieldPath, String)>,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The text a source is printed as: its kind, and for a derived value its step and the location
/// it read; for an imported value the file.
#[must_use]
pub fn render_source(source: &ValueSource) -> String {
    match source {
        ValueSource::ExplicitArgument => "explicit_argument".to_owned(), // BORROW: the line owns its text
        ValueSource::ExperimentFile => "experiment_file".to_owned(), // BORROW: the line owns its text
        ValueSource::ProjectConfig => "project_config".to_owned(), // BORROW: the line owns its text
        ValueSource::UserConfig => "user_config".to_owned(),       // BORROW: the line owns its text
        ValueSource::Derived { step, from, .. } => match from {
            Some(from) => format!("derived {step} from {from}"),
            None => format!("derived {step}"),
        },
        ValueSource::CoreDefault => "core_default".to_owned(), // BORROW: the line owns its text
        ValueSource::Imported { file, .. } => format!("imported {file}"),
        ValueSource::Unrecorded => "unrecorded".to_owned(), // BORROW: the line owns its text
        _ => "unknown".to_owned(),                          // BORROW: the line owns its text
    }
}

/// The text of each entry's source, in the order of `entries`.
#[must_use]
pub fn render_sources(entries: &[SourceEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| render_source(entry.source()))
        .collect()
}

/// The lines of the text form: `<path>\t<value as JSON>\t<source>`, one per value and per setting,
/// sorted by path.
#[must_use]
pub fn render_values(
    values: &[ResolvedValue],
    settings: &[ResolvedValue],
    sources: &[SourceEntry],
    paint: Paint,
) -> Vec<String> {
    let values: BTreeMap<&FieldPath, String> = values
        .iter()
        .chain(settings)
        .map(|resolved| {
            let text = resolved
                .value()
                .map_or_else(|| "-".to_owned(), |value| value.as_value().to_string()); // BORROW: the line owns its text
            (resolved.path(), text)
        })
        .collect();
    let texts = render_sources(sources);
    sources
        .iter()
        .zip(texts)
        .map(|(entry, source)| {
            let value = values.get(entry.path()).map_or("-", |text| text.as_str()); // BORROW: explicit .as_str()
            format!(
                "{}\t{value}\t{}",
                paint.bold(entry.path().as_str()), // BORROW: explicit .as_str()
                paint.dim(&source)
            )
        })
        .collect()
}

/// Prints the report: one line per value or per failure under `text`, else the document, without
/// its `schema` field.
fn print_report(
    report: &ResolutionReport,
    text: bool,
    out: &mut dyn std::io::Write, // TRAIT_OBJECT: stdout, or a buffer
) -> Result<(), OpError> {
    let failed = |e| OpError::failed("resolve", e);
    let paint = Paint::detect();
    match report {
        ResolutionReport::Failed { failures, .. } if text => failures
            .iter()
            .try_for_each(|f| writeln!(out, "{}\t{}\t{}", paint.red("failed"), f.id, f.explanation))
            .map_err(failed),
        ResolutionReport::Resolved {
            values,
            settings,
            sources,
            ..
        } if text => render_values(values, settings, sources, paint)
            .iter()
            .try_for_each(|line| writeln!(out, "{line}"))
            .map_err(failed),
        ResolutionReport::Failed { .. } | ResolutionReport::Resolved { .. } | _ => {
            let mut document =
                serde_json::to_value(report).map_err(|e| OpError::failed("resolve", e))?;
            if let Some(fields) = document.as_object_mut() {
                fields.remove("schema");
            }
            if matches!(report, ResolutionReport::Resolved { .. }) {
                writeln!(out, "{document:#}").map_err(failed)
            } else {
                writeln!(out, "{document}").map_err(failed)
            }
        }
    }
}

/// Resolves the experiment and prints what its settings come to.
///
/// # Errors
/// The errors of [`resolve`]; when a check fails or `plugins.dirs` names something that is not a
/// directory, every failure is printed before the exit, which is 2.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let Args {
        experiment,
        fields,
        output,
    } = args;
    let request = ExperimentRequest {
        experiment,
        overrides: fields,
    };
    let Outcome { record, error } = resolve(&context("resolve", store)?, &request).await?;
    print_report(&record, output.text(), &mut std::io::stdout().lock())?;
    error.map_or(Ok(Exit::Success), Err)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use candler_schemas::primitives::{FieldPath, NameToken, RelPath};
    use candler_schemas::values::{SourceEntry, ValueSource};

    use super::render_sources;

    /// Guards: O1 — the source printer gives each of the eight kinds a text of its own, and a
    /// derived source names its step and, when it has one, the location it read. A live
    /// resolution reaches six of the eight; `imported` and `unrecorded` come only from imported
    /// runs, so this row alone reaches them. Oracle: hand-built entries of the eight kinds.
    /// Bite: a kind that shares another's text, or a derived source that drops its step or its
    /// `from`.
    #[test]
    fn o1_the_source_printer_names_all_eight_kinds() {
        let path: FieldPath = "model.id".parse().expect("a path");
        let step: NameToken = "image_id@1".parse().expect("a step");
        let file: RelPath = "runs/a/manifest.json".parse().expect("a file");
        let sources = [
            ValueSource::ExplicitArgument,
            ValueSource::ExperimentFile,
            ValueSource::ProjectConfig,
            ValueSource::UserConfig,
            ValueSource::derived(step.clone()), // BORROW: the next entry needs the step too
            ValueSource::derived_from(step, "reference_pin@1".to_owned()), // BORROW: the entry owns its text
            ValueSource::CoreDefault,
            ValueSource::imported(file),
            ValueSource::Unrecorded,
        ];
        let entries: Vec<SourceEntry> = sources
            .into_iter()
            .map(|source| SourceEntry::new(path.clone(), source)) // BORROW: each entry owns its path
            .collect();
        let texts = render_sources(&entries);
        let distinct: BTreeSet<&String> = texts.iter().collect();
        assert_eq!(distinct.len(), 9, "nine distinct texts: {texts:?}");
        let derived = texts.get(4).expect("the derived text");
        assert!(derived.contains("image_id@1"), "{derived}");
        let from = texts.get(5).expect("the derived-from text");
        assert!(
            from.contains("image_id@1") && from.contains("reference_pin@1"),
            "{from}"
        );
        assert!(!derived.contains("reference_pin@1"), "{derived}");
    }
}
