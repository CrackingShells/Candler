//! `candler show`: stored outcomes, or their rates.

use candler_core::ops::error::OpError;
use candler_core::ops::show::{rates, show};
use candler_schemas::listing::{CellRate, Rates, ShowCounts};
use serde_json::Value;

use super::{Exit, context};
use crate::Cli;

/// The arguments of `candler show`.
#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// Print the per-cell rates of one evaluator instead of the outcomes; the evaluator is the
    /// one the store holds when `--evaluator` is absent. not an experiment setting: it chooses
    /// what the call prints.
    #[arg(long)]
    pub rates: bool,
    /// The evaluator whose outcomes are shown, as `name@version` or a bare version one evaluator
    /// holds; every evaluator when absent. not an experiment setting: it narrows which stored
    /// outcomes the call prints.
    #[arg(long)]
    pub evaluator: Option<String>,
    /// Print the output as text, or as TOML, instead of its JSON record. not an experiment
    /// setting: it is how the output is read.
    #[arg(long, value_enum)]
    pub format: Option<ShowFormat>,
}

/// The output formats of `candler show`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ShowFormat {
    /// Lines for a person.
    Text,
    /// TOML.
    Toml,
}

/// Prints the outcomes or the rates.
///
/// # Errors
/// The errors of the `show` and `rates` operations, and [`OpError::Failed`] when the output cannot
/// be written.
pub async fn run(cli: &Cli, args: &ShowArgs) -> Result<Exit, OpError> {
    let context = context("show", cli.store.as_deref())?;
    let evaluator = args.evaluator.as_deref();
    let text = if args.rates {
        render_rates(&rates(&context, evaluator).await?, args.format)?
    } else {
        render_counts(&show(&context, evaluator).await?, args.format)?
    };
    print!("{text}");
    Ok(Exit::Success)
}

/// The rates in the format asked for, the JSON record by default.
fn render_rates(record: &Rates, format: Option<ShowFormat>) -> Result<String, OpError> {
    Ok(match format {
        None => {
            let text = serde_json::to_string(record).map_err(|e| OpError::failed("show", e))?;
            format!("{text}\n")
        }
        Some(ShowFormat::Toml) => rates_toml(record),
        Some(ShowFormat::Text) => record
            .cell
            .iter()
            .map(|(cell, rate)| format!("{cell}\t{}\t{}\n", rate.gate, rate.quality))
            .collect::<Vec<_>>()
            .concat(),
    })
}

/// The rates as a TOML document: one `[cell."<cell hex>"]` table per cell in key order, each with
/// `gate = [num, den]` and `quality = [num, den]`, one blank line between tables and one trailing
/// newline. No cell gives an empty document.
fn rates_toml(record: &Rates) -> String {
    let pair = |rate: &Value| {
        let parts: Vec<String> = rate
            .as_array()
            .into_iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        parts.join(", ")
    };
    let tables: Vec<String> = record
        .cell
        .iter()
        .map(|(cell, CellRate { gate, quality })| {
            format!(
                "[cell.\"{cell}\"]\ngate = [{}]\nquality = [{}]\n",
                pair(gate),
                pair(quality)
            )
        })
        .collect();
    tables.join("\n")
}

/// The counts in the format asked for, the JSON record by default.
fn render_counts(record: &ShowCounts, format: Option<ShowFormat>) -> Result<String, OpError> {
    Ok(match format {
        None => {
            let text = serde_json::to_string(record).map_err(|e| OpError::failed("show", e))?;
            format!("{text}\n")
        }
        Some(ShowFormat::Toml) => {
            toml::to_string(record).map_err(|e| OpError::failed("show", e))?
        }
        Some(ShowFormat::Text) => record
            .counts
            .iter()
            .flat_map(|(evaluator, by_status)| {
                by_status
                    .iter()
                    .map(move |(status, count)| format!("{evaluator}\t{status}\t{count}\n"))
            })
            .collect::<Vec<_>>()
            .concat(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use candler_schemas::listing::{CellRate, Rates};
    use serde_json::json;

    use super::rates_toml;

    /// Guards: `show --rates --format toml` writes one table per cell in key order, with each rate
    /// as `[num, den]` and one blank line between tables.
    /// Oracle: the document written by hand.
    /// Bite: a pair written without the space after the comma, or tables run together.
    #[test]
    fn rates_are_written_as_one_toml_table_per_cell() {
        let cell = |gate: [u64; 2], quality: [u64; 2]| CellRate {
            gate: json!(gate),
            quality: json!(quality),
        };
        let record = Rates::new(BTreeMap::from([
            ("a".repeat(64), cell([1, 3], [3, 5])),
            ("b".repeat(64), cell([2, 2], [0, 4])),
            ("c".repeat(64), cell([0, 0], [0, 0])),
        ]));
        let expected = format!(
            "[cell.\"{a}\"]\ngate = [1, 3]\nquality = [3, 5]\n\n[cell.\"{b}\"]\ngate = [2, 2]\nquality = [0, 4]\n\n[cell.\"{c}\"]\ngate = [0, 0]\nquality = [0, 0]\n",
            a = "a".repeat(64),
            b = "b".repeat(64),
            c = "c".repeat(64)
        );
        assert_eq!(rates_toml(&record), expected);
    }
}
