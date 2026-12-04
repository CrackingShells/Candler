//! The retired treatment forms: the `[treatment]` table, the `request.treatment` setting and the
//! `treatment` build entry. They are recognised only to be refused with the reference that
//! replaces them, at `skills.<name>`.
//!
//! The file reader, the command line's `--set` and the build-entry reader all build the refusal
//! here, so one text says how to write each form.

use serde_json::Value;

use super::ExecutionError;
use crate::primitives::FieldPath;

/// The setting the retired form was written at.
const SETTING: &str = concat!("request.", "treatment");
/// The prefix of the retired build entry.
const ENTRY_PREFIX: &str = concat!("treatment", ":");
/// Where a repository keeps the skills a harness reads: the root of `skills.<name>` references.
const SKILLS_ROOT: &str = ".claude/skills";

/// A retired form of the treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RetiredForm {
    /// The `[treatment]` table of the experiment file.
    Table,
    /// The setting `request.treatment`, as a fixed value, a factor or a `--set` argument.
    Setting,
    /// A build entry with the retired `treatment` prefix.
    BuildEntry,
}

impl RetiredForm {
    /// How the form was written.
    const fn written(self) -> &'static str {
        match self {
            Self::Table => "the `[treatment]` table",
            Self::Setting => "the setting `request.treatment`",
            Self::BuildEntry => "a `treatment` build entry",
        }
    }

    /// The form the entry text `text` is, when it is a retired build entry.
    #[must_use]
    pub fn of_entry(text: &str) -> Option<(Self, &str)> {
        text.strip_prefix(ENTRY_PREFIX)
            .map(|inside| (Self::BuildEntry, inside))
    }
}

/// The retired form `path` is the setting of, when it is `request.treatment` or lies below it.
#[must_use]
pub fn retired_treatment_form(path: &FieldPath) -> Option<RetiredForm> {
    path.relative_to(SETTING).map(|_| RetiredForm::Setting)
}

/// The text of a string field of a retired treatment table, or `fallback`.
fn field<'a>(held: Option<&'a Value>, key: &str, fallback: &'a str) -> &'a str {
    held.and_then(|table| table.get(key))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
}

impl ExecutionError {
    /// The refusal of a retired form. `held` is what the author wrote: the `[treatment]` table or
    /// the value of `request.treatment` (a name, or a table with `name`, `tag`, `commit` and
    /// `source`), or the path after the retired `treatment` prefix of a build entry. The message shows the same
    /// configuration as a reference at `skills.<name>`.
    #[must_use]
    pub fn treatment_form_retired(form: RetiredForm, held: Option<&Value>) -> Self {
        let name = held
            .and_then(Value::as_str)
            .map_or_else(|| field(held, "name", "<name>"), |text| text);
        let replacement = if form == RetiredForm::BuildEntry {
            let inside = held.and_then(Value::as_str).unwrap_or("<path>");
            format!(
                "write `ref:skills.<name>/{inside}` for a file inside the skill's reference, with the reference at `skills.<name>`"
            )
        } else {
            let source = field(held, "source", "<source>");
            let mut table = format!("{{ source = \"{source}\", path = \"{SKILLS_ROOT}/{name}\"");
            for key in ["tag", "commit"] {
                if let Some(text) = held
                    .and_then(|table| table.get(key))
                    .and_then(Value::as_str)
                {
                    table.push_str(format!(", {key} = \"{text}\"").as_str());
                }
            }
            table.push_str(" }");
            format!(
                "write the skill as a reference, `\"skills.{name}\" = {table}` under `[fixed]`, or as the levels of a factor at `skills.{name}`"
            )
        };
        Self::TreatmentFormRetired {
            form: form.written(),
            replacement,
        }
    }
}
