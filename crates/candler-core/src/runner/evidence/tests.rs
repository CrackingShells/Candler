//! Guards for the evidence of a run: the input-leak check and the run tree. The expected values
//! are hand-written lists and the digests of hand-built files.

use super::{Evidence, InputDigest, Inputs, OutputDigest};
use crate::runner::evidence::leak::input_leak;
use crate::runner::evidence::tree::tree_json;
use candler_schemas::execution::{InvalidReason, RunTree};
use candler_schemas::primitives::Digest;

// Provenance, B24: the OS `shasum -a 256` of two hand-built 24-byte files.
//   printf 'ground truth 0123456789\n' > in.txt       -> 42b22b52...9738
//   printf 'ground truth 0123456780\n' > changed.txt  -> 6492dc56...25c8
// `changed.txt` differs from `in.txt` in its last digit and has the same size.
const INPUT_SHA: &str = "sha256:42b22b52728d3215127e823468ab6e90dad57cdf69578d9026b4b9e82ce79738";
const CHANGED_SHA: &str = "sha256:6492dc566b9d985350373770c60703943802488188e17a70cf85e8ac23c825c8";

fn digest(text: &str) -> Digest {
    text.parse().expect("a digest")
}

fn evidence(path: &str, sha: &str) -> Evidence {
    Evidence {
        outputs: vec![OutputDigest {
            path: path.to_owned(), // BORROW: the evidence owns its path
            digest: digest(sha),
            executable: false,
        }],
        tree: RunTree::builder().build().expect("an empty tree"),
    }
}

/// Guards: I10 — an output that copies an input is refused, whatever its name or size.
/// Oracle: OS sha256 of hand-built files.
/// Bite: compare sizes instead of digests (here, paths, since the evidence holds no sizes).
#[test]
fn b24_digest_equal_output_is_a_leak() {
    let inputs = Inputs {
        digests: vec![InputDigest {
            path: "data/in.txt".to_owned(), // BORROW: the inputs own their path
            digest: digest(INPUT_SHA),
        }],
    };
    assert_eq!(
        input_leak(&evidence("renamed/copy.txt", INPUT_SHA), &inputs),
        Some(InvalidReason::InputLeak)
    );
    // Positive control: one byte changed, same size and same name, stays valid.
    assert_eq!(
        input_leak(&evidence("data/in.txt", CHANGED_SHA), &inputs),
        None
    );
}

/// The name of the file that marks a directory as an agent environment.
const ENV_MARKER: &str = "pyvenv.cfg";

/// The evidence of a run that produced `paths`, each with the same content.
fn outputs_of(paths: &[&str]) -> Evidence {
    Evidence {
        outputs: paths
            .iter()
            .map(|path| OutputDigest {
                path: (*path).to_owned(), // BORROW: the evidence owns its path
                digest: digest(INPUT_SHA),
                executable: false,
            })
            .collect(),
        ..evidence("unused", INPUT_SHA)
    }
}

/// The paths of the tree built from `evidence` and `inputs`, in tree order.
fn tree_paths(evidence: &Evidence, inputs: &Inputs) -> Vec<String> {
    tree_json(evidence, inputs)
        .expect("a tree")
        .entries()
        .iter()
        .map(|entry| entry.path().as_str().to_owned()) // BORROW: the list owns its paths
        .collect()
}

/// Guards: the run tree lists what the agent produced. No path under a directory that holds the
/// environment marker enters it (the marker included), at any depth, and no path under a
/// read-only input mount point does; a sibling whose name only starts like one stays.
/// Oracle: the fixture tree of the driver's discovery guard (`out/a.txt`, a `venv/` with its
/// marker and `lib/`, a read-only input path), extended with a nested environment and
/// near-miss names; the kept list is written by hand.
/// Bite: make the marker match no output name, or drop the input mount points from the filter.
#[test]
fn b39_environment_and_input_mounts_never_enter_the_tree() {
    let marker = format!("venv/{ENV_MARKER}");
    let nested = format!("tools/env/{ENV_MARKER}");
    let near_marker = format!("venvish/{ENV_MARKER}.bak");
    let produced = outputs_of(&[
        "out/a.txt",
        marker.as_str(), // BORROW: explicit .as_str()
        "venv/lib/python3.12/site-packages/x.py",
        nested.as_str(), // BORROW: explicit .as_str()
        "tools/env/bin/python",
        "tools/run.sh",
        near_marker.as_str(), // BORROW: explicit .as_str()
        "inputs/corpus/a.txt",
        "inputs/corpus/deep/b.txt",
        "inputs/corpusx/b.txt",
    ]);
    let inputs = Inputs {
        digests: vec![InputDigest {
            path: "inputs/corpus".to_owned(), // BORROW: the inputs own their path
            digest: digest(INPUT_SHA),
        }],
    };
    assert_eq!(
        tree_paths(&produced, &inputs),
        [
            "inputs/corpusx/b.txt",
            "out/a.txt",
            "tools/run.sh",
            near_marker.as_str(), // BORROW: explicit .as_str()
        ]
    );
    // Positive control: with no marker and no input, every output is listed.
    let plain = outputs_of(&["out/a.txt", "venv/lib/python3.12/site-packages/x.py"]);
    assert_eq!(
        tree_paths(&plain, &Inputs::default()),
        ["out/a.txt", "venv/lib/python3.12/site-packages/x.py"]
    );
}

/// Guards: an environment made at the workspace root makes the whole workspace an environment,
/// so the run tree is empty.
/// Oracle: the empty list.
/// Bite: make the marker match no output name.
#[test]
fn b39_an_environment_at_the_root_hides_the_workspace() {
    let produced = outputs_of(&[ENV_MARKER, "out/a.txt", "lib/x.py"]);
    assert_eq!(
        tree_paths(&produced, &Inputs::default()),
        Vec::<String>::new()
    );
}

/// Guards: I10 — copying an empty file leaks nothing, and copying a non-empty input still does.
/// Oracle: the sha256 of the empty string, `e3b0c442...b855` (`printf '' | shasum -a 256`), and
/// of `alpha` (`printf alpha | shasum -a 256`), both literal.
/// Bite: the empty match counted.
#[test]
fn declared_input_empty_match_is_no_leak_and_a_real_copy_is() {
    const ALPHA: &str = "sha256:8ed3f6ad685b959ead7022518e1af76cd816f8e8ec7ccdda1ed4018e8f2223f8";
    const EMPTY: &str = "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let evidence = |sha: &str| Evidence {
        outputs: vec![OutputDigest {
            path: "copy.txt".to_owned(),
            digest: sha.parse().expect("a digest"),
            executable: false,
        }],
        tree: RunTree::builder().build().expect("an empty tree"),
    };
    let inputs = |sha: &str| Inputs {
        digests: vec![InputDigest {
            path: "in.txt".to_owned(),
            digest: sha.parse().expect("a digest"),
        }],
    };
    assert!(input_leak(&evidence(EMPTY), &inputs(EMPTY)).is_none());
    let alpha = ALPHA;
    assert!(input_leak(&evidence(alpha), &inputs(alpha)).is_some());
}

/// Guards: the census records what a driver says it loaded: the instruction files as
/// `census.instructions`, `{path, scope}` each in the order given, and nothing at all, never an
/// empty list, for a run that showed none.
/// Oracle: the expected value written out by hand; the driver crates pin what each driver reports.
/// Bite: record an empty list for no files, or reorder the files.
#[test]
fn the_census_records_the_files_a_driver_loaded_in_order_and_nothing_for_none() {
    use super::census::census_instructions;
    use candler_harness::spec::{LoadedFile, LoadedScope};
    let loaded = [
        LoadedFile::new("/home/agent/a.md".to_owned(), LoadedScope::User),
        LoadedFile::new("AGENTS.md".to_owned(), LoadedScope::Project),
    ];
    let value = census_instructions(&loaded)
        .expect("a value")
        .expect("something recorded");
    assert_eq!(value.path().to_string(), "census.instructions");
    assert_eq!(
        serde_json::to_value(value.value()).expect("json"),
        serde_json::json!([
            {"path": "/home/agent/a.md", "scope": "user"},
            {"path": "AGENTS.md", "scope": "project"},
        ])
    );
    assert!(census_instructions(&[]).expect("no error").is_none());
}
