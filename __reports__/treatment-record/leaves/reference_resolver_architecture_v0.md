# reference_resolver: architecture (v0)

**Date**: 2026-12-03 · **Leaf**: `reference_resolver` (depth 3) · **Status**: proposed, waiting for the coordinator's go

## Summary

One new step, `reference_pin@1`, replaces each reference of a cell by its pin. It does so through
one pin function and one seam function, both in a new `resolve/reference.rs`. The old
`[treatment]` input is translated by a shim inside `treatment_identity@1`, which calls the same pin
function. Image, ground truth and fragments never see `source`: they read the pin and a shared
extraction held in a `PinStore`. Five points of the spec do not match the code (see Findings);
none blocks the design, two need a ruling.

```mermaid
flowchart LR
    F["reference in fixed / level<br/>skills.x = {source, path?, tag?, commit?}"] --> RT["layers.rs relative_to<br/>takes_reference(path) → source absolute"]
    L["[treatment] / request.treatment"] --> SH["shim: legacy.rs<br/>source absolute (moved out of layers.rs)"]
    RT --> RP["reference_pin@1"]
    SH --> TI["treatment_identity@1 (shim step)<br/>reference = {source, path: skills subtree, tag, commit}"]
    RP --> PS
    TI --> PS
    subgraph PS["PinStore::pin(reference)  (one per plan, keyed by the written reference)"]
        S["local_source()  ← THE SEAM<br/>url refused today; remote fetch tomorrow"] --> G["rev-parse tag/commit → commit"]
        G --> X["extract at commit: tree_at / show_file<br/>(no commit: the directory as it is)"]
        X --> D["digest: tree.rs tree digest"]
    end
    PS --> PIN["pin {path, digest, commit?, tag?} → cell value<br/>source → sources[] (Derived.from)"]
    PS --> EXT[("Arc&lt;Extracted&gt; by pin")]
    EXT --> IMG["image: ref: context / requirements"]
    EXT --> GT["ground_truth: every pinned reference"]
    PIN --> IMG
```

## What exists today (read through colgrep)

| Concept | Where | Fact |
|:--|:--|:--|
| Pin | `identity.rs::TreatmentIdentityStep` | Reads setting `request.treatment` (a `TreatmentSpec`, `source` absolute), `rev-parse`s tag/commit with `run_git`, derives root `treatment = {name, tag, commit}` with `derive_from(.., source)`, then `skill_tree_refusal` archives `<source_root>/<name>` as a check `skill_tree@1`. |
| Extraction | `identity.rs::tree_at`, `show_file` | `pub(super)`, below a commit, `git archive` / `git show`, scratch `RecordDir`, links refused, `ARCHIVE_LIMIT`. `tree_at` refuses an empty path (no root). Neither says blob or tree. |
| Digest | `tree.rs::BuildContext::digest` | Canonical digest of `{dockerfile, context[{path, digest}]}`. Needs a Dockerfile; no tree-only form. |
| Location rule | `layers.rs::FileValues::relative_to`, `is_location` | Known location settings, plus `request.treatment` special case (`treatment_source_under`); `treatment:` prefix is skipped in two places (build context, requirements list). |
| `treatment:` readers | `image.rs::{context_dir, source_of, checkout_of}`; `plugin_environment.rs::location_texts` skips the prefix | `checkout_of` re-reads `request.treatment.source` and `treatment.commit` per entry. Fragments' lists reach `source_of` through `Fragment::list`. |
| Ground truth | `ground_truth.rs::treatment_exposures` | Archives the skill tree again (a second extraction), scans it. `walk_files` already digests a file or a directory. |
| `sources[]` | `Resolution.sources: Vec<SourceEntry>`, `ValueSource::Derived{step, from}` | `StepReport::derive_from(path, value, from)` fills `from`; `Layered::origin` keeps it by path. |
| Step order | `steps/mod.rs::register_m2b_steps` | treatment, plugin_environment, ground_truth (gate), image, harness, session, egress. |
| Path table | `resolve/paths.rs` | No `skills` row. `NO_PATH` says skills reach no path. |

## The step, its input and output

- **Input**: `ctx.values` and `ctx.settings`. It walks the values for paths where
  `candler_schemas::execution::takes_reference(path)` holds and the value is a JSON object, and
  reads each as a `Reference`. A string at `instructions.*` is inline text and is skipped. No key
  decides. It also reads every `ref:` entry of `isolation.build.context` and
  `isolation.build.requirements` (experiment or fragment; the fragment's values are derived by
  `plugin_environment@1`, which therefore runs first).
- **Output**: per reference, one derived value at the same path (the pin) with
  `derive_from(path, pin, <absolute source>)`. Pin = `ReferencePin::new(digest)` with `path`,
  `commit`, `tag` set. `source` is only in `Derived.from`, hence in `sources[]`, hence never in
  the hash. A `ref:` entry whose config path has no reference in the cell fails the check
  `reference_absent@1`; a URL source fails `reference_source_not_local@1`. Both are mapped to
  codes by a `ReferenceRefusal` enum and one more branch in `preflight.rs::step_refusal`, the
  same shape as `GroundTruthRefusal`.
- **A derived value must outrank the reference it replaces.** Today `Layered::resolve` ranks
  explicit, file, project, user, then derived, so a derived `skills.x` would lose to the file's
  table. Decision: in `resolve()`, at a path where `takes_reference` holds, the derived candidate
  comes first. This reuses the one predicate and adds no list. Rejected: a new `StepReport`
  field `replaces` (a second mechanism for one rule).

## The seam and the pin function (all in `resolve/reference.rs`)

```text
async fn local_source(supervisor: &Supervisor, source: &str) -> Result<LocalSource, PreflightError>
struct LocalSource { dir: PathBuf /* absolute, existing */, git: bool }
```

- It takes the absolute `source` text the location rule produced and returns the directory every
  git call and every walk uses. A URL scheme is refused here (`reference_source_not_local`); a
  non-existing directory is refused; `git` is `git rev-parse --git-dir` through `run_git`.
- A remote feature changes only this function: a URL becomes a fetch into a store cache
  directory, and the function returns that directory with `git: true`. It is already `async` and
  already holds the `Supervisor` and the deadline-bound `run_git`, as the
  `reports/remote-reference-sources` architecture needs. It will also need a store handle: the
  signature gains one parameter then, and its two callers are inside `PinStore`.
- `PinStore::pin(&Reference) -> Arc<Pinned>` calls the seam, resolves tag and commit (the
  existing `resolve_commit`, moved), extracts and digests. `Pinned = {pin, Extracted}`.
- Extraction reuses `tree_at` and `show_file`, moved from `identity.rs` to `reference.rs` since
  they no longer belong to an identity step. Two gaps force small changes, no new helper
  overlapping them: `tree_at` accepts "no path" (the root of the source: `git archive <commit>`
  with no pathspec); and a `path` may be a file or a directory, which neither function can tell,
  so one `git cat-file -t <commit>:./path` (a `run_git` call) chooses between them. That is the
  one new helper, `kind_at`; justified because `show_file` and `tree_at` each fail on the other
  kind with no way to branch on the error.
- No commit (a non-git directory, or a git directory with neither tag nor commit): the directory
  is read as it is; the pin has no commit. A git directory with neither is the open question Q1.

## The digest

`BuildContext::digest` hashes a Dockerfile that a reference has not. I split the per-file loop of
`BuildContext::of` into a function `tree.rs::tree_digests(&Listing) -> BTreeMap<String, Digest>`
that `of` calls too, and add `tree.rs::tree_digest(&Listing)`, the canonical digest of
`{"context": [{path, digest}]}`, the same shape and canonicalisation as `BuildContext::to_json`
minus the Dockerfile. A file extraction is the sha256 of its bytes. Links in a tree are already
refused by `tree_at`. Rejected: a fake Dockerfile (bytes of nothing) in `BuildContext`, which
puts a lie in a type the image step relies on.

## Once per plan, and where it is shared

This step runs once per cell. The sharing is the `PinStore`: a `tokio::sync::Mutex` over
`HashMap<WrittenReference, Arc<OnceCell<Arc<Pinned>>>>`, one `Arc<PinStore>` created in
`register_m2b_steps` (a field of `M2bServices`, so the planner constructs it once) and handed
to `reference_pin@1`, the shim step, the image step and the ground-truth step. The key is the
reference as written after the location rule (absolute `source`, `path`, `tag`, `commit`), so
any cell that holds an equal reference gets the same `Arc`, concurrent cells wait on the
`OnceCell` rather than extract twice, and a tag is resolved once per plan. Readers find the
extraction by the pin they read in `ctx.values` (a second map `pin → Arc<Pinned>`, filled by the
same call). The extraction lives until the `PinStore` is dropped, at the end of the plan; the
scratch directories go with it. At depth 4 the planner holds the store across its cells and has
nothing else to write. A single `resolve` (the CLI's `candler resolve`) builds a store of one
cell and behaves as today.

## The shim (legacy `[treatment]` and `request.treatment`)

- **Where**: a new `resolve/legacy.rs`, whose doc names `manifest_v2` as the leaf that deletes
  it. It holds (a) `treatment_source_under`, moved out of `layers.rs`, which `relative_to` still
  calls for the path `request.treatment` (the guards call `relative_to` and expect it); and (b)
  `reference_of(spec, skills) -> Reference`.
- **What it emits**: a reference at the path `skills.<name>`, with `source` = the spec's source,
  `path` = `SkillTree::subtree(treatment)` (`<source_root>/<name>`, for Claude Code
  `.claude/skills/<name>`), `tag` and `commit` copied. The step `treatment_identity@1`
  (`TreatmentIdentityStep::new(supervisor, skills)`, signature unchanged) pins it through
  `PinStore`, derives the pin at `skills.<name>`, and derives the root `treatment =
  {name, tag, commit}` from the pin (commit as resolved) with the same `from`. The check
  `skill_tree@1` stays: a pin that finds no tree fails with the old message.
- **Which name**: the spec's `name`, the `[treatment] name` (or `request.treatment.name`, or a
  factor level's), the `Name` that `SkillTree::name` already requires to be one plain path
  segment. Depth 2 admitted `-` in a `FieldPath` segment so `skills.htn-creator` parses. A name
  that is no field-path segment is refused at the step.
- **`treatment:<path>` entries** go through the shim too: `reference_of_entry(spec, commit,
  path)` builds `{source, path, commit}` and calls `PinStore::pin`, so a read is the same code as
  a `ref:` read, from the repo root as `treatment:` always was. `checkout_of` is deleted.
  `git grep request.treatment.source` then prints only `legacy.rs`.

## Readers

| Reader | Change |
|:--|:--|
| image `isolation.build.context`, `requirements` | Entry starts `ref:` → `RefEntry::from_str`, pin looked up at `config_path` in `ctx.values`, extraction from `PinStore`, join `subpath`. Context: the directory in the shared extraction (no re-archive, no owned `Extracted`); requirements: the file's bytes. |
| plug-in fragments | Same code: a fragment's entry reaches `source_of` and `context_dir` through `Fragment::list` and `text_at`. `plugin_environment.rs::location_texts` and the two `relative_to` skips learn the `ref:` prefix (one constant, `REFERENCE_SOURCE_PREFIX`). |
| ground truth | `treatment_exposures` becomes `reference_exposures`: for each pin at a `takes_reference` path, `walk_files` over the extraction (a file or a directory, the existing helper) against `truth.named`. Nothing is archived again. Order: ground truth after `reference_pin@1`. |

New order: `plugin_environment`, `reference_pin`, `treatment_identity` (shim), `ground_truth`,
`image`, `harness`, `session`, `egress`. The old note "the treatment first, its commit is where
requirement sources are read" holds still: both pins precede the image.

## `resolve/paths.rs`

One row, `skills` (`Kind::Below`, `Class::Value`, `Reach::Agent(&[AgentSetting::Skills])`), and
the `NO_PATH` entry for skills goes. Which paths take a reference is not repeated: the row says a
path exists, `takes_reference` says it takes a reference. `--set skills.htn-creator=…` and the
unknown-path check see it. I have not yet read the contract-page generator that prints `NO_PATH`;
step 2 reads it before the edit.

## Reuses, removes, rejected

- **Reuses**: `tree_at`, `show_file`, `resolve_commit` (moved, not copied); `run_git`;
  `Walk`/`Listing` and the per-file digest of `tree.rs`; `walk_files` in ground truth;
  `takes_reference`, `Reference`, `ReferencePin`, `RefEntry`; `derive_from`/`Derived.from`; the
  step registry and `step_refusal`.
- **Removes**: `checkout_of`; `treatment_exposures`' own archive; the `request.treatment` branch
  of `relative_to` (moves to `legacy.rs`, still called); the git calls in
  `TreatmentIdentityStep::run`.
- **Rejected**: a pin per reader (re-extracts, and drifts); the extraction path in the pin
  (a path into scratch would enter the hash); one step that also pins the shim reference
  (the guards register `TreatmentIdentityStep` alone and expect it to pin); a cache in the
  step instead of a shared store (cells would not share).

## Findings against the spec

1. **`resolve/preflight.rs` holds no `request.treatment.source` code.** The rewrite is in
   `layers.rs`; the reads are in `identity.rs`, `image.rs`, `ground_truth.rs`. The CLI
   (`crates/candler/src/commands/preflight.rs::request_settings`, `input_for_level`) also
   passes `request.treatment` through `relative_to`; those two stay untouched (outside this
   scope, `planner_cli`'s) and keep working because `relative_to` keeps handling the setting.
2. **"The special cases are gone from `layers.rs`" cannot hold with "existing guards stay green
   unchanged".** `guard_treatment_source` calls `FileValues::relative_to` on a bare
   `request.treatment` and registers `TreatmentIdentityStep::new(supervisor, skills)` alone. So
   the special case moves to the shim (`legacy.rs`, called from `relative_to`), not out of the call path.
3. **The shim's `path` needs the driver's `SkillTree`** (`.claude/skills/<name>`), which is only
   known to the step, not at the input boundary. It is therefore built in the step.
4. **A derived value cannot replace a file-layer value today** (layer order), see the step above.
5. **`BuildContext::digest` needs a Dockerfile**, see the digest above.

## Open points for the coordinator

- **Q1: a git directory with neither tag nor commit.** The design says "never from the working
  tree", but no commit is named. Proposal: read the directory as it is, pin without commit, as
  for a non-git directory (today's treatment with no tag and no commit has no pin at all).
  Alternative: refuse, naming `tag` or `commit`. I recommend the first.
- **Q2: `ref:` on `isolation.build.requirements` takes a subpath, and so does `context`.** Today
  `treatment:<path>` there is a file path in the repository (`show_file`; the file name is the
  lock source's name) and in `context` a non-empty directory path (`tree_at` refuses an empty
  one). `RefEntry` requires `/<subpath>` and `RelPath` refuses `.` and empty, so a whole
  reference cannot be a build context and a requirement is always a file inside the extraction.
  Behaviour is the same as today's, with the base moving from the repo root to the reference's
  `path`. Recommend leaving it; say if the whole extraction should be a context.
- **Q3: fragments' own references.** Only `ref:` entries in fragments are in scope. A fragment
  holding a reference table at `skills.*` would be pinned by the same step (it runs after the
  plug-in step) but no fragment schema allows it today; `driver_layouts` or `manifest_v2` owns
  that decision.

## Go

Go, 2026-12-03 (coordinator). Rulings: the design is accepted as written, with `PinStore` shared through `M2bServices`; the shim lives only in `resolve/legacy.rs` and `relative_to` only calls into it; Q1 (a git directory with neither tag nor commit is read as it stands) and Q2 (a `ref:` entry names a subpath, for context and requirements) are in the spec; Q3 (references in fragments) is out of scope and listed as not covered.
