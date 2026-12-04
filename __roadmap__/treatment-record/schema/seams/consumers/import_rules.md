# Import rules

**Goal**: Import rules name references with `[[reference]] {path, pointer}`, and an imported run records a reference at its configuration path with the tag the source gives, beside the old `[treatment]` rule during the expand phase (critical)
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/reference-import`, worktree from `feat/treatment-record` after depth 3 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/reference-resolver` and `feat/driver-layouts` are merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 3 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ A rules file with `[[reference]] path = "skills.htn-creator", pointer = "/skill"` turns a source value `htn-creator@v0.4.2` into a value at `skills.htn-creator` that holds `{tag = "v0.4.2"}`, with no commit and no digest (the import's stated limit, written in the rule's doc comment)
- ⬜ Two `[[reference]]` rows at different paths import side by side; a row at a path that takes no reference is refused with a code naming the path
- ⬜ The old `[treatment] {pointer, resolved}` rule still imports unchanged and writes no reference value (it reads `name@tag` through the same one reader as `[[reference]]`), so `guard_import_mini`, its oracle cell digests and `guard_ingest` pass unchanged; its doc comment names `manifest_v2` as the leaf that deletes it and rewrites `gen_vectors.py`'s legacy rules and `cell_digest.toml` in the reference form
- ⬜ An imported reference never claims a commit it does not have: a test shows the stored value of an imported run has no `commit` and no `digest`
- ⬜ `cargo nextest run -p candler-core -E 'test(/import::|guard_import_mini/)'`, `cargo nextest run -p candler -E 'test(/^guard_ingest::/)'`, and `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` pass
**References**: the campaign README's Context and Gotchas; `__reports__/treatment-record/leaves/reference_schemas_v0.md`; code: `crates/candler-core/src/import/` (the rules parser, `manifest.rs`), `crates/candler/src/commands/ingest.rs`; the rules file of the consumer, `import/htn-results-rules.toml` in htn-eval-clean (read only)
**Reuses**: the rules parser and its pointer reader; `Reference` from `candler-schemas`; the path catalogue for which paths take a reference
**Removes**: nothing yet; the `[treatment]` rule is deleted by `manifest_v2`, and the per-leaf import record (with `maps_one_to_one`) is `writers`'
**Verifier**: `spec-verifier`, one pass. Attack: an imported pin claiming a commit or digest it does not have; a record that disagrees with the rules; a second parser of pointers; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-core/src/import/**`, `crates/candler/src/commands/ingest.rs`, their guard files. No runner, analysis or comparison changes; the manifest the import writes keeps today's `factors` until `writers`.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read the import rules parser and `import/manifest.rs` through colgrep. Write an architecture report sized to this leaf covering where `[[reference]]` is parsed, how a pointer value becomes a reference value, how the old rule is translated, what it reuses and the alternatives it rejected. Send it to the coordinator and wait for the go; the coordinator reads it against `planner_cli`'s report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/import_rules_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(importer): import references by rule`

## Step 2: The [[reference]] rule
**Goal**: Imported runs carry references at their configuration paths.
**Implementation Logic**:
Load the `designing-tests` skill. Write the guards of gates 1, 2 and 4 first and see them red. Parse `[[reference]] {path, pointer}`; read `name@tag` into `{tag}`; refuse a path that takes no reference. Translate `[treatment]` into the same value and keep its guards passing.
**Deliverables**: the rules parser and its value builder in `import/`; their guards
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/import::|guard_import_mini/)'` and `cargo nextest run -p candler -E 'test(/^guard_ingest::/)'` (expected: PASS)
**Commit**: `feat(importer): name a reference in the import rules`

## Step 3: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: guards red then green, what was reused, the translation and its owner, any helper added with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/import_rules_v0.md`
**Consistency Checks**: `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` and `cargo check --workspace` (expected: PASS)
**Commit**: `reports(importer): close the import rules`
