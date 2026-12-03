//! The shim of the retired `[treatment]` form: `request.treatment` and the `treatment:<path>`
//! build entries become references.
//!
//! A treatment is a name, a tag and commit, and the `source` of the checkout whose skill tree it
//! names. Here it is read as the reference `{source, path: <skills root>/<name>, tag, commit}` at
//! `skills.<name>`, which the identity step pins like any other reference, and a
//! `treatment:<path>` entry as the reference `{source, path, commit}`. The skills root is the
//! driver's [`SkillTree`], which only the step holds, so the translation is made there.
//!
//! `manifest_v2` deletes this module, the identity step that calls it, and the one call
//! `FileValues::relative_to` makes into it.

use std::path::Path;
use std::str::FromStr;

use candler_harness::skills::SkillTree;
use candler_schemas::execution::{GitCommit, Reference, TreatmentRef, TreatmentSpec, paths};
use candler_schemas::primitives::{FieldPath, RelPath};

use super::preflight::{PreflightError, ResolveContext};
use super::reference::absolute;

fn failed(detail: String) -> PreflightError {
    PreflightError::Failed { detail }
}

/// Whether the value at `path` is a table whose `source` is a location: the setting
/// `request.treatment`, the one table that holds a `source` and is not at a reference path.
#[must_use]
pub(crate) fn holds_source(path: &FieldPath) -> bool {
    path.as_str() == paths::REQUEST_TREATMENT
}

/// The path `skills.<name>` and the reference the treatment `spec` stands for.
///
/// # Errors
/// [`PreflightError::Failed`] when the treatment names no source, or its name is not one plain
/// path segment. A relative source is read against `cwd`, as a library caller wrote it.
pub(crate) fn reference_of(
    spec: &TreatmentSpec,
    skills: SkillTree,
    cwd: &Path,
) -> Result<(FieldPath, Reference), PreflightError> {
    let source = spec.source.as_deref().ok_or_else(|| {
        failed(
            "the treatment names no source: set `treatment.source` in the experiment file's \
             `[treatment]`"
                .to_owned(), // BORROW: the error owns its text
        )
    })?;
    let subtree = skills
        .subtree(&spec.reference())
        .map_err(|e| failed(e.to_string()))?; // BORROW: .to_string() gives owned text
    let path = FieldPath::from_str(&format!("{}.{}", paths::SKILLS, spec.name)).map_err(|e| {
        failed(format!(
            "the treatment name `{}` is no path segment: {e}",
            spec.name
        ))
    })?;
    let reference = reference_at(
        &absolute(cwd, source),
        &subtree,
        spec.tag.as_deref(),
        spec.commit.as_ref(),
    )?;
    Ok((path, reference))
}

/// The reference `{source, path, tag, commit}`. `Reference` is non-exhaustive and has no
/// constructor, so it is read from its own wire form.
fn reference_at(
    source: &str,
    path: &str,
    tag: Option<&str>,
    commit: Option<&GitCommit>,
) -> Result<Reference, PreflightError> {
    RelPath::from_str(path).map_err(|e| failed(e.to_string()))?; // BORROW: .to_string() gives owned text
    let mut table = serde_json::Map::new();
    table.insert("source".to_owned(), source.into()); // BORROW: owned keys for the table
    table.insert("path".to_owned(), path.into()); // BORROW: owned keys for the table
    if let Some(tag) = tag {
        table.insert("tag".to_owned(), tag.into()); // BORROW: owned keys for the table
    }
    if let Some(commit) = commit {
        table.insert("commit".to_owned(), serde_json::json!(commit)); // BORROW: owned keys for the table
    }
    serde_json::from_value(serde_json::Value::Object(table)).map_err(|e| failed(e.to_string())) // BORROW: .to_string() gives owned text
}

fn read<T: serde::de::DeserializeOwned>(ctx: &ResolveContext, text: &str) -> Option<T> {
    let value = ctx.value_at(text).ok().flatten()?;
    serde_json::from_value(value.clone()).ok() // BORROW: `.clone()` hands the JSON to the deserializer
}

/// The reference of the resolved treatment's skill tree, at the commit the identity step pinned.
/// `None` when the cell holds no treatment, or one with no source or no commit, or when the
/// identity step already pinned it at `skills.<name>`.
pub(crate) fn pinned_reference(ctx: &ResolveContext, skills: SkillTree) -> Option<Reference> {
    let spec: TreatmentSpec = read(ctx, paths::REQUEST_TREATMENT)?;
    let pinned: TreatmentRef = read(ctx, paths::TREATMENT)?;
    pinned.commit.as_ref()?;
    let (path, mut reference) = reference_of(&spec, skills, &ctx.config.cwd).ok()?;
    if ctx.get(&path).is_some() {
        return None;
    }
    reference.tag = pinned.tag;
    reference.commit = pinned.commit;
    Some(reference)
}

/// The reference a `treatment:<inside>` entry names: `inside` of the treatment's checkout at the
/// commit it is pinned to.
///
/// # Errors
/// [`PreflightError::Failed`] when the treatment names no source or is pinned to no commit, or
/// `inside` is no relative path.
pub(crate) fn entry_reference(
    ctx: &ResolveContext,
    entry: &str,
    inside: &str,
) -> Result<Reference, PreflightError> {
    let pinned: TreatmentRef = read(ctx, paths::TREATMENT).ok_or_else(|| {
        failed(format!(
            "`{entry}` needs a treatment, and the cell holds none"
        ))
    })?;
    let commit = pinned.commit.ok_or_else(|| {
        failed(format!(
            "`{entry}` needs a treatment pinned to a commit, and the treatment has none"
        ))
    })?;
    let spec: TreatmentSpec = read(ctx, paths::REQUEST_TREATMENT).ok_or_else(|| {
        failed(format!(
            "`{entry}` needs a treatment, and the cell holds none"
        ))
    })?;
    let source = spec.source.ok_or_else(|| {
        failed(format!(
            "`{entry}` is read from the treatment's checkout, and the treatment names no \
             `treatment.source`"
        ))
    })?;
    reference_at(
        &absolute(&ctx.config.cwd, &source),
        inside,
        None,
        Some(&commit),
    )
    .map_err(|e| failed(format!("`{entry}`: {e}")))
}
