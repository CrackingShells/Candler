//! Where a harness lays out the references of a cell: the rows each driver holds, and the two
//! things read from them, the answer of [`HarnessDriver::layout`] and the exclusions of `collect()`.
//!
//! A driver builds one [`HarnessLayout`] from its own constants and hands it to both readers, so the
//! drivers hold rows and no logic, and `collect()` can never leave out less than `layout` lays out.

use std::str::FromStr as _;

use candler_schemas::execution::paths::{INSTRUCTIONS_GLOBAL, INSTRUCTIONS_WORKSPACE, SKILLS};
use candler_schemas::execution::takes_reference;
use candler_schemas::primitives::{FieldPath, RelPath, plain_segment};

use crate::driver::{HarnessDriver, Target};
use crate::spec::FileRoot;

/// The name of the skill a path `skills.<name>` holds: a path that takes a reference below
/// `skills` (one segment, as [`takes_reference`] decides), whose name is also a plain file name. A
/// path deeper than that, `skills.a.b`, is no skill's.
pub(crate) fn skill_name(path: &FieldPath) -> Option<&str> {
    if !takes_reference(path) {
        return None;
    }
    path.relative_to(SKILLS).filter(|name| plain_segment(name))
}

/// The rows of one harness: where its skills, its global instruction file and its workspace
/// instruction file go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarnessLayout {
    harness: &'static str,
    skills_dir: &'static str,
    global_file: String,
    workspace_file: &'static str,
}

impl HarnessLayout {
    /// The rows of the harness `harness`: skills under `skills_dir` of the workspace, the global
    /// instruction text at `global_file` of the agent's home, the workspace text at
    /// `workspace_file` of the workspace.
    #[must_use]
    pub fn new(
        harness: &'static str,
        skills_dir: &'static str,
        global_file: impl Into<String>,
        workspace_file: &'static str,
    ) -> Self {
        Self {
            harness,
            skills_dir,
            global_file: global_file.into(),
            workspace_file,
        }
    }

    /// Where the reference at `path` is laid out, or `None` when this harness lays nothing out
    /// there: the skill `skills.<name>`, `instructions.global.<this harness>` and
    /// `instructions.workspace`. This is the answer [`HarnessDriver::layout`] gives.
    #[must_use]
    pub fn target(&self, path: &FieldPath) -> Option<Target> {
        if let Some(name) = skill_name(path) {
            let dir = RelPath::from_str(&format!("{}/{name}", self.skills_dir)).ok()?;
            return Some(Target::Dir {
                root: FileRoot::Workspace,
                dir,
            });
        }
        if path.relative_to(INSTRUCTIONS_GLOBAL) == Some(self.harness) {
            let path = RelPath::from_str(&self.global_file).ok()?;
            return Some(Target::File {
                root: FileRoot::Home,
                path,
            });
        }
        if path.as_str() == INSTRUCTIONS_WORKSPACE {
            let path = RelPath::from_str(self.workspace_file).ok()?;
            return Some(Target::File {
                root: FileRoot::Workspace,
                path,
            });
        }
        None
    }

    /// The globs of what a run's output leaves out because the layout puts it in the workspace
    /// outside the harness's configuration directory: the workspace instruction file, at the root
    /// only. The skill directory lies inside the configuration directory, which `collect()`
    /// already leaves out whole, and the agent's home is not in the workspace.
    #[must_use]
    pub fn workspace_exclusions(&self) -> Vec<String> {
        vec![self.workspace_file.to_owned()] // BORROW: .to_owned() makes the owned glob
    }
}

/// The default of [`HarnessDriver::layout`]: the skills of [`HarnessDriver::skills`] and nothing
/// else, so a driver that has not been given rows lays out what it laid out before.
pub(crate) fn from_skills(
    driver: &(impl HarnessDriver + ?Sized),
    path: &FieldPath,
) -> Option<Target> {
    let name = skill_name(path)?;
    let dir = RelPath::from_str(&driver.skills().target_dir(name)).ok()?;
    Some(Target::Dir {
        root: FileRoot::Workspace,
        dir,
    })
}
