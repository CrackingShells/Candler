//! The refusals the binary raises itself, and the one place a verb's failure is written for
//! stderr.
//!
//! [`CliRefusal`] holds the refusals that only a command line can raise. [`render`] writes a
//! failure as `candler: <message>` when text is asked for, and otherwise as the error's one
//! `refusal/1` record.

use candler_core::ops::error::OpError;
use candler_schemas::refusal::{Refusal, RefusalRecord, Side};
use candler_schemas::refusal_table;

/// A refusal of the command line or the environment of the binary.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CliRefusal {
    /// `kill` was not confirmed: stdin is not a terminal, or the question was not answered yes.
    #[error(
        "nothing was stopped: pass -y to confirm; `candler ps` lists the jobs that would be stopped"
    )]
    KillNotConfirmed,
    /// The command line is not one the parser accepts.
    #[error("{message}")]
    UsageInvalid {
        /// The parser's own text.
        message: String,
    },
}

/// The path of a [`CliRefusal`]: the command line is no document.
fn cli_refusal_path(_: &CliRefusal) -> Option<String> {
    None
}

refusal_table! {
    CliRefusal, path = cli_refusal_path;
    KillNotConfirmed { .. } => row(
        "config.kill_not_confirmed",
        Side::Config,
        "`kill` stopped nothing because it was not confirmed: stdin is not a terminal, or the question was not answered `y` or `yes`; `-y` confirms, and `candler ps` lists the jobs that would be stopped.",
        "-",
    ),
    UsageInvalid { .. } => row(
        "cli.usage_invalid",
        Side::Config,
        "The command line is not one the parser accepts: an unknown option, a missing argument, or a value such as a `--set` without `=`.",
        "-",
    ),
}

/// The `refusal/1` record, on one line, of a command line the parser refused, with the parser's own
/// text as the message.
#[must_use]
pub fn usage_record(message: &str) -> String {
    let refusal = CliRefusal::UsageInvalid {
        message: message.to_owned(), // BORROW: the refusal owns the text
    };
    let record = RefusalRecord::new(
        Refusal::code(&refusal),
        Refusal::side(&refusal),
        message.to_owned(), // BORROW: the record owns the text
    );
    serde_json::to_string(&record).unwrap_or_else(|_| format!("candler: {message}"))
}

/// What `candler` prints on stderr for `error`: one `refusal/1` record on one line, or
/// `candler: <message>` when `text` is set.
#[must_use]
pub fn render(error: &OpError, text: bool) -> String {
    if text {
        format!("candler: {error}")
    } else {
        serde_json::to_string(&error.record()).unwrap_or_else(|_| format!("candler: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use candler_schemas::refusal::Catalogued as _;

    use super::CliRefusal;

    /// Guards: R1 — every row of the binary's own refusals equals its row in `[cli]` of
    /// `codes.toml`, with the same code, side, enum and variant, and every `[cli]` row is raised
    /// by a variant.
    ///
    /// Oracle: `docs/contract/codes.toml`, read and never generated from the code.
    ///
    /// Bite: change the side of a variant of `CliRefusal`; add a row to `[cli]` that no variant
    /// raises.
    #[test]
    fn r1_the_binary_rows_equal_codes_toml() {
        let table = include_str!("../../../../docs/contract/codes.toml")
            .parse::<toml::Table>()
            .unwrap();
        let cli = table["cli"].as_table().unwrap();
        let mut raised = Vec::new();
        for row in CliRefusal::rows() {
            let who = format!("{}::{}", row.enum_name, row.variant);
            let registered = cli
                .get(row.code)
                .unwrap_or_else(|| panic!("{who}: code {} is not in [cli]", row.code));
            assert_eq!(
                registered["side"].as_str(),
                Some(row.side.as_str()),
                "{who}"
            );
            assert_eq!(registered["enum"].as_str(), Some(row.enum_name), "{who}");
            assert_eq!(registered["variant"].as_str(), Some(row.variant), "{who}");
            raised.push(row.code);
        }
        for code in cli.keys() {
            assert!(
                raised.contains(&code.as_str()),
                "[cli] row {code} is raised by no variant of the binary"
            );
        }
    }
}
