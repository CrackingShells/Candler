# Reference schemas

**Goal**: The experiment file accepts a reference `{source, path?, tag?, commit?}` at the configuration paths that take one, treats it as one leaf for ownership, parses `ref:<config path>/<subpath>` build entries, and carries the pin type, all as additions beside the old form (critical)
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/reference-schemas`, worktree from `feat/treatment-record` after depth 1 merged and the design go is recorded
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds
- [ ] `[nl]` `__reports__/treatment-record/leaves/design_amendment_v0.md` records Eliott's go
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ An experiment file with `skills.htn-creator = { source = "../..", path = ".claude/skills/htn-creator", tag = "v0.4.2" }` and one with `instructions.global.claude-code = { source = ".", path = "variants/AGENTS-b.md" }` parse, and a factor whose levels are such references builds a plan whose footprint for that factor is exactly `{skills.htn-creator}` (one leaf, not `source`/`path`/`tag`); a reference-shaped table at a path that takes none is not read as a reference: below a path that is not table-valued it flattens to its leaves, which the core refuses as `experiment.unknown_path`, and at `hooks` it stays a free-key table; `leaves_of` over held values with a reference, or a pin-shaped object, at `skills.htn-creator` yields exactly that path
- ⬜ A free-key table and a reference table at the same depth are told apart by the path catalogue alone, never by the keys a value happens to have: a test shows a free-key table with a key named `source` stays a free-key table
- ⬜ `ref:skills.htn-creator/scripts/requirements.txt` parses into the config path and the subpath; a dotted config path and a subpath with dots both parse; `treatment:<path>` still parses (expand phase)
- ⬜ `ReferencePin {path, digest, commit?, tag?}` exists with a canonical form that has no `source`
- ⬜ The schemas are regenerated (`CANDLER_BLESS_SCHEMAS=1 cargo nextest run -p candler-schemas drift`, then the same without the variable passes); the diff of every existing schema file is additive only
- ⬜ `cargo nextest run -p candler-schemas`, `cargo clippy -p candler-schemas --all-targets -- -D warnings` and `cargo check --workspace` pass; each commit touches only `crates/candler-schemas/` (CONTRIBUTING.md §Versioning)
**References**: the campaign README's Context (reference form) and Gotchas; `__design__/architecture.md` §Configuration by reference as amended; code: `crates/candler-schemas/src/execution.rs` (`TABLE_VALUED_PATHS`, `Level::fills`, `leaves_of`, `footprint`, `check_overlaps`, `ExperimentFile::build`, `TreatmentRef`), `crates/candler-schemas/src/execution/paths.rs` (the path constants), `crates/candler-schemas/src/primitives.rs` (`FieldPath`, `RelPath`)
**Reuses**: the path catalogue in `execution/paths.rs` and `TABLE_VALUED_PATHS`, extended with whether a path takes a reference instead of a second parallel list; `leaves_of`/`footprint`, which stop at a reference as they stop at `prompt.values` today; `FieldPath` and `RelPath` parsing; `Digest` from `primitives.rs`; the existing refusal catalogue for the new code
**Removes**: nothing (expand phase); `TreatmentRef` and `TreatmentSpec` stay until `manifest_v2`
**Verifier**: `spec-verifier`, one pass. Attack: a reference not treated as one leaf; ambiguity between a reference table and a free-key table; the `ref:` grammar on dotted paths; a second catalogue of paths beside the existing one; and accretion (a duplicated helper, a second way to do one thing, a dead path, a naive slow path)

Scope boundary: `crates/candler-schemas/` only. No resolver, driver or reader changes; the core still compiles unchanged.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read `execution.rs` and `execution/paths.rs` through colgrep: how a path is classed, how `TABLE_VALUED_PATHS` keeps a table whole, how `Level::fills` and `leaves_of` produce footprints. Write an architecture report sized to this leaf covering:
- where the reference type sits, with a small diagram;
- how a path is marked as taking a reference in the existing catalogue;
- where the one-leaf rule enters `leaves_of`;
- the `ref:` entry type and its parser;
- `ReferencePin` and its canonical form;
- what it reuses and the alternatives it rejected (for example, recognising a reference by its keys).

Send it to the coordinator and wait for the go.
**Deliverables**: `__reports__/treatment-record/leaves/reference_schemas_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(schemas): place the reference form in the experiment file`

## Step 2: The reference form and the one-leaf rule
**Goal**: References parse at their paths and own one leaf.
**Implementation Logic**:
Load the `designing-tests` skill. Write the guards of the first two gates first and see them red. Add `Reference` with `source` (a local directory as text; URL refusal is the resolver's), `path` (a `RelPath`, default the root), `tag` and `commit`. Mark `skills.<name>`, `instructions.global.<harness>` and `instructions.workspace` as taking a reference in the existing path catalogue. Make `leaves_of` stop at a reference. The paths for hooks, MCP server trees and agent plug-ins do not take one (D10). An inline string at `instructions.global.<harness>` stays valid, so C1 keeps passing.
**Deliverables**: `crates/candler-schemas/src/execution.rs` or a new `execution/reference.rs` (`Reference`), `execution/paths.rs` (the catalogue entries), `leaves_of`; their guards
**Consistency Checks**: `cargo nextest run -p candler-schemas` (expected: PASS)
**Commit**: `feat(schemas): accept a reference at the paths that take one`

## Step 3: The ref: grammar and the pin type
**Goal**: Build entries can name a reference, and the resolver has a type to fill.
**Implementation Logic**:
Add the `ref:` entry type, parsed into the config path and the subpath: a config path that takes a reference, then `/`, then a `RelPath`. Keep `treatment:` parsing beside it. Add `ReferencePin {path, digest, commit?, tag?}`; its canonical form, the one the cell digest hashes, has no `source`. Regenerate the schemas and check that the diff is additive.
**Deliverables**: the `ref:` entry type and parser; `ReferencePin`; regenerated schema files under `crates/candler-schemas/schema/`
**Consistency Checks**: `cargo nextest run -p candler-schemas drift` without the bless variable, then `cargo check --workspace` (expected: PASS)
**Commit**: `feat(schemas): name a reference from a build entry and pin it`

## Step 4: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, `allow(dead_code)` or new `pub` item with no caller outside tests: `Reference`, `ReferencePin` and the `ref:` type are used by the resolver at depth 3, so say so in their doc comments. Write the leaf report: guards red then green, with messages; what was reused; and any helper that was added, with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/reference_schemas_v0.md`
**Consistency Checks**: `cargo clippy -p candler-schemas --all-targets -- -D warnings` and `git grep -n confirm_ -- crates/candler-schemas` prints nothing (expected: PASS)
**Commit**: `reports(schemas): close the reference schemas`
