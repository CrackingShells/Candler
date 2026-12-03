# Reference resolver

**Goal**: One resolve step, `reference_pin@1`, pins every reference in a cell through one local-git-directory seam, and every downstream reader (image build context, ground truth, plug-in fragments) reads that pin instead of `request.treatment.source` (critical)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/reference-resolver`, worktree from `feat/treatment-record` after depth 2 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/reference-schemas` is merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 2 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ `reference_pin@1` turns each reference of a cell into `ReferencePin {path, digest, commit?, tag?}`: a tag resolves to its commit, `path` is extracted at that commit, and the digest is the content digest of the extraction; a non-git local directory, and a git directory with neither `tag` nor `commit`, are read as they stand and get a digest and no commit; `source` lands in `sources[]` and never in the hashed values (a test shows two sources at the same commit give the same cell digest)
- ⬜ Every reference's local `source` is made absolute and lexically normalised, from the file's directory by `relative_to` at the paths `takes_reference` names, or from the cwd under `--set` (a join in `reference_pin@1` that `planner_cli` deletes); the `request.treatment.source` special case leaves `layers.rs`'s own logic: `relative_to` only calls into the shim in `resolve/legacy.rs` (`resolve/preflight.rs` holds no old-form site)
- ⬜ An old `[treatment]` or `request.treatment` input is translated by the shim in `resolve/legacy.rs`, built inside the identity step because it needs `SkillTree`, into a reference at `skills.<name>`, so the existing core guards (`guard_resolve`, `guard_treatment_context`, `guard_treatment_source`) stay green unchanged; the shim's doc comment names `manifest_v2` as the leaf that deletes it
- ⬜ `ref:<config path>/<subpath>` entries in `isolation.build.context` and `isolation.build.requirements`, in experiment files and in plug-in fragments, read the extraction of that reference, and must name a subpath inside it; a `ref:` entry with no reference at that path in the cell is refused with `config.reference_absent`; `treatment:` still works through the shim
- ⬜ `GroundTruthStep` scans every referenced tree and file, not only the skill tree; a test shows a referenced instructions file that holds an evaluator-only input is refused
- ⬜ R2: a reference whose `source` has a URL scheme is refused with `config.reference_source_not_local`; R2 is written here (it cannot be written on the base), seen red, then green
- ⬜ `cargo nextest run -p candler-core -E 'test(/resolve::|guard_resolve|guard_image|guard_ground_truth|guard_plugin_environment|guard_treatment_/)'` and `cargo clippy -p candler-core --all-targets -- -D warnings` pass; the new codes are appended to `docs/contract/codes.toml`
**References**: the campaign README's Context and Gotchas; `__reports__/treatment-record/leaves/reference_schemas_v0.md`; `__reports__/remote_reference_sources/00-architecture_v0.md` on branch `reports/remote-reference-sources` (the seam this leaf leaves); code: `crates/candler-core/src/resolve/steps/identity.rs` (`TreatmentIdentityStep`, `tree_at`, `show_file`, `skill_tree_refusal`), `crates/candler-core/src/tree.rs` (`BuildContext`, `digest`), `resolve/layers.rs` (`is_location`), `resolve/preflight.rs`, `resolve/steps/image.rs` (`checkout_of`), `resolve/steps/ground_truth.rs` (`treatment_exposures`), `resolve/paths.rs`
**Reuses**: `identity.rs::tree_at` and `show_file` for extraction, `tree.rs::BuildContext::digest` for the content digest, `layers.rs::is_location` for every `source`, `supervise/git.rs::run_git` for every git call, the existing step registry for `reference_pin@1`, the refusal catalogue for the new codes
**Removes**: `TreatmentIdentityStep` and `treatment_identity@1` behind the new step (the name stays registered for the shim until `manifest_v2`); the `request.treatment.source` rewriting in `layers.rs` (moved into `resolve/legacy.rs` until `manifest_v2`); `checkout_of`'s read of `request.treatment.source`; `treatment_exposures`' skill-only scan
**Verifier**: `spec-verifier`, one pass. Attack: a reader still reading `request.treatment.source`; a pin that omits the digest or lets `source` into the hash; ground truth missing a referenced file; a checkout read anywhere but through the local-git-directory seam; a reference extracted more than once per plan; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-core/src/resolve/**`, `crates/candler-core/src/tree.rs`, its tests and guard files, and `docs/contract/codes.toml`. No runner, jobs, harness or analysis changes (those are `planner_cli`, `driver_layouts` and `readers`).

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read the resolve module through colgrep: how `TreatmentIdentityStep` pins today, how `tree_at` and `show_file` extract, how `is_location` rewrites, where `request.treatment.source` is read. Write an architecture report sized to this leaf covering:
- the step, its input (cell values) and output (pins plus `sources[]`), with a diagram that shows the single local-git-directory function;
- where the shim sits and what it emits;
- how image, ground truth and fragments receive the pin;
- what it reuses, what it deletes, and the alternatives it rejected (for example a pin per reader).

Send it to the coordinator and wait for the go; the coordinator reads it against `driver_layouts`' report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/reference_resolver_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(resolve): pin every reference through one seam`

## Step 2: The pin step, the location rule and the shim
**Goal**: References are pinned once, and the old input still resolves.
**Implementation Logic**:
Load the `designing-tests` skill. Write the guard of the first gate first and see it red. Add `reference_pin@1`, walking the cell values for references. One function takes a reference's `source` and returns its local git directory (or the plain directory with no git); it is the seam the remote-source feature extends, so name it and say so in its doc comment. Resolve `tag`/`commit`, extract `path` with `tree_at`/`show_file`, digest with `BuildContext::digest`. Apply `is_location` to every `source` and delete the special cases. Write the shim in `resolve/legacy.rs`: `[treatment]` and `request.treatment` become a reference at `skills.<name>`.
**Deliverables**: `reference_pin@1` in `resolve/steps/`; the seam function; the shim in `resolve/legacy.rs`; their guards
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/resolve::|guard_resolve|guard_treatment_/)'` (expected: PASS)
**Commit**: `feat(resolve): pin every reference of a cell`

## Step 3: Readers of the pin, ground truth and the refusals
**Goal**: Downstream readers take the pin, and the two durable refusals hold.
**Implementation Logic**:
Write the guards of gates 4 to 6 first and see them red. Parse `ref:` entries in the image build context and in plug-in fragments, and read the extraction already made by `reference_pin@1` (never archive again). Keep `treatment:` through the shim. Extend `GroundTruthStep` to every referenced tree and file. Add `config.reference_absent` and `config.reference_source_not_local` to `codes.toml`; write R2 and see it red before the refusal lands.
**Deliverables**: `resolve/steps/image.rs` (`ref:`), the fragment parsing, `resolve/steps/ground_truth.rs`; the two codes; R2
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/guard_image|guard_ground_truth|guard_plugin_environment/)'` and `git grep -n 'request.treatment.source' -- crates/candler-core/src/resolve` prints only the shim (expected: PASS)
**Commit**: `feat(resolve): read references from build entries and ground truth`

## Step 4: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: guards red then green, with messages; what was reused; the shim and its owner; any helper added, with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/reference_resolver_v0.md`
**Consistency Checks**: `cargo clippy -p candler-core --all-targets -- -D warnings` and `cargo check --workspace` (expected: PASS)
**Commit**: `reports(resolve): close the reference resolver`
