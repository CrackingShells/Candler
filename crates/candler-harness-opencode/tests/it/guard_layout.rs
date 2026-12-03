//! Where each driver lays out a reference, and what its `collect()` leaves out because of it.
#![cfg(test)]

use std::path::Path;
use std::str::FromStr as _;

use candler_harness::agent_config::names_another_harness;
use candler_harness::driver::{HarnessDriver, Target};
use candler_harness::spec::{CollectSpec, FileRoot, Observed, Workspace};
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_schemas::primitives::{FieldPath, RelPath};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn dir(root: FileRoot, text: &str) -> Res<Option<Target>> {
    Ok(Some(Target::Dir {
        root,
        dir: RelPath::from_str(text)?,
    }))
}

fn file(root: FileRoot, text: &str) -> Res<Option<Target>> {
    Ok(Some(Target::File {
        root,
        path: RelPath::from_str(text)?,
    }))
}

/// Guards: both drivers answer the same reference paths, each with its own harness's place; a path
/// no driver lays out (hooks, MCP servers, plug-ins, a bare root, a name that is no segment) is
/// `None` in both, and another harness's global text is `None` here and named as another
/// harness's by `names_another_harness`.
/// Oracle: the rows of the design's layout contract, written by hand.
/// Bite: map `instructions.global.<any key>` to the harness's file, or `hooks.<h>` to a target.
#[test]
fn both_drivers_lay_out_the_same_paths_in_their_own_places() -> Res<()> {
    let claude = ClaudeCodeDriver::new();
    let opencode = OpenCodeDriver::new();
    let cc_global = FieldPath::from_str("instructions.global.claude-code")?;
    let oc_global = FieldPath::from_str("instructions.global.opencode")?;
    let rows: [(&str, Option<Target>, Option<Target>); 12] = [
        (
            "skills.htn-creator",
            dir(FileRoot::Workspace, ".claude/skills/htn-creator")?,
            dir(FileRoot::Workspace, ".opencode/skills/htn-creator")?,
        ),
        (
            "instructions.workspace",
            file(FileRoot::Workspace, "CLAUDE.md")?,
            file(FileRoot::Workspace, "AGENTS.md")?,
        ),
        (
            "instructions.global.claude-code",
            file(FileRoot::Home, ".claude/CLAUDE.md")?,
            None,
        ),
        (
            "instructions.global.opencode",
            None,
            file(FileRoot::Home, ".xdg/config/opencode/AGENTS.md")?,
        ),
        ("instructions.global.other", None, None),
        ("instructions.global", None, None),
        ("skills", None, None),
        ("skills.a.b", None, None),
        ("hooks.claude-code", None, None),
        ("hooks.opencode", None, None),
        ("mcp.servers.s", None, None),
        ("instructions", None, None),
    ];
    for (text, want_claude, want_opencode) in rows {
        let path = FieldPath::from_str(text)?;
        assert_eq!(claude.layout(&path), want_claude, "claude-code at {text}");
        assert_eq!(opencode.layout(&path), want_opencode, "opencode at {text}");
    }
    assert!(!names_another_harness(&cc_global, "claude-code"));
    assert!(names_another_harness(&cc_global, "opencode"));
    assert!(names_another_harness(&oc_global, "claude-code"));
    // No driver lays these out, and neither is another harness's.
    for text in [
        "instructions.global.other",
        "hooks.opencode",
        "instructions.global",
    ] {
        assert!(
            !names_another_harness(&FieldPath::from_str(text)?, "claude-code"),
            "{text}"
        );
    }
    Ok(())
}

/// Guards: `OpenCode`'s collect leaves out its skill tree and the workspace instruction file at the
/// root only, besides the whole `.opencode` directory it always left out.
/// Oracle: the layout rows written by hand.
/// Bite: leave the layout's exclusions out of `collect`.
#[test]
fn opencode_collect_leaves_out_what_it_lays_out() {
    let specs =
        OpenCodeDriver::new().collect(&Workspace::new(Path::new(".")), &Observed::default());
    let globs: Vec<&str> = specs
        .iter()
        .filter_map(|spec| {
            let CollectSpec::File { glob, .. } = spec else {
                return None;
            };
            Some(glob.as_str()) // BORROW: .as_str() borrows the glob
        })
        .collect();
    for left_out in [
        "!.opencode/**",
        "!**/.opencode/**",
        "!.opencode/skills/**",
        "!AGENTS.md",
    ] {
        assert!(globs.contains(&left_out), "{left_out} in {globs:?}");
    }
    assert!(globs.contains(&"**/*"));
}
