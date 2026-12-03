# Manifest v2: architecture (v0)

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

Leaf `manifest_v2`, depth 5, branch `feat/manifest-v2`. Scope: the schemas crate break, then the compile migration it forces. Read through colgrep and direct reads of `candler-schemas/src/execution.rs`, the run manifest and `Comparable`, `candler-harness/src/{skills,driver}.rs`, `resolve/legacy.rs`, `runner/plan.rs`, `jobs/orchestrate/session.rs`, `import/manifest.rs`, the inventory and the depth 2 to 4 reports.

## Executive summary

- **Problem.** `ExperimentFile::build` computes one footprint per owner and drops it; `cells()` drops the level indices; the manifest keeps `factors: Vec<FieldPath>`, which readers turn back into ownership with prefix rules. The typed root `treatment` and the `[treatment]` form still exist beside the reference form.
- **Change.** `Plan` keeps `footprints`, `cells()` yields `Cell { values, levels }`, `treatment_of(cell)` is the one producer of `[{factor, owns, level}]`, and `run-manifest/2` stores it in place of `factors`. The old forms and their shims go; an old file gets a refusal that shows the reference spelling.
- **Biggest risks.** (1) every cell digest changes by exactly the removed `treatment` key (spec wording below); (2) the planner's per-treatment-level machinery (`Levels`, `JobSpec.levels`, `treatment_levels`) goes, which is most of the step 3 diff; (3) removing the typed root forces small edits in reader files the spec fences off.

## Findings against the spec (need your ruling)

| # | Finding | Proposal |
|:--|:--|:--|
| S1 | **"A digest field changed beyond the typed root (a test compares the cell digest of a file with no treatment before and after)" cannot be read literally.** `ComparableBody` serialises `treatment` for every cell, so *every* digest changes when the key goes; there was no file "with no treatment" before. | The check is an oracle: the new digest of a cell equals the digest of the old body with the `treatment` key deleted, computed by `gen_vectors.py` (independent of Rust). That shows nothing else moved. Old stores are refused anyway (`run-manifest/1`, D7). |
| S2 | **Scope boundary vs the typed root.** `compare.rs` (`TYPED_ROOTS`, `part_json("treatment")`), `analysis/blocking.rs::level_of` and `analysis/report.rs::factors_between` read `comparable.treatment()`; they stop compiling. The spec lets readers change "only through the accessor". | I delete only the `treatment` arms those three files hold (no logic added), and the rest reads through the accessor. Their tests that assert on the typed root stay `readers`'. Say if you want otherwise. |
| S3 | **The accessor cannot return "today's factor paths".** Today's `factors` are the *varying* paths; one manifest knows only `owns`. The accessor returns the sorted union of `owns`. A factor with a leaf constant across its levels (`model {id, effort}` with one `effort`) reads broader than before, which is exactly R01's bug and `readers`' to fix. | Accept. Fixtures that use one-leaf factors are unaffected. Rows that depend on the old narrower set are listed in the leaf report. |
| S4 | **`treatment:` build entries.** The spec retires `[treatment]` and `request.treatment` with the new code; it does not say what `isolation.build.context = "treatment:x"` gets once its grammar is gone (it would be an unknown relative path). | Same code, same message pattern (`ref:skills.<name>/x`), raised in `resolve/layers.rs`/the image step where `is_entry` stood. Cheap, and it keeps the break gentle. Say if you want it left as a plain path error. |
| S5 | **Where the code lives.** The spec says the schemas error is mapped by the core. A `candler-schemas` variant needs a row in `[schemas]`; `--set request.treatment` is a CLI input. | One schemas variant `ExecutionError::TreatmentFormRetired { form, hint }` (the file forms), and one `CliRefusal` variant for `--set`; both carry the code `config.treatment_form_retired`. If the catalogue test forbids two variants on one code, the CLI path calls the schemas constructor so only one variant exists. |

## The model

```mermaid
flowchart LR
  F[experiment file<br/>fixed, factors] --> B["build()<br/>footprint per owner<br/>check_overlaps"]
  B --> P["Plan<br/>fixed, levels, caps<br/>+ footprints (one set per factor)"]
  P --> C["cells()<br/>Cell { values, levels }"]
  C --> PL["planner<br/>resolves, pins references<br/>replaces cell.values"]
  PL --> T["treatment_of(cell)<br/>[{factor, owns, level}]"]
  P -. "footprints, never recomputed" .-> T
  T --> M["RunManifest.treatment<br/>run-manifest/2, outside the cell digest"]
  PL --> D["Comparable (no typed treatment)<br/>cell digest"]
```

| Type | Shape | Why |
|:--|:--|:--|
| `Plan.footprints` | `Vec<BTreeSet<FieldPath>>`, one per declared factor, in written order | The set `build` already computes (`footprint`, `leaves_of`) and checks (`check_overlaps`); the fixed set stays a local of `build` |
| `Cell` | `{ values: Vec<ResolvedValue>, levels: Vec<usize> }`, `non_exhaustive`, public fields | `levels[i]` is the level index of factor `i`. The planner assigns `cell.values` its resolved values (pins in place of references) and passes the cell on, so no constructor is added |
| `ExperimentFile::treatment_of(&Cell)` | `Vec<TreatmentEntry>` in factor order | Reads `Plan.footprints[i]` and the cell's values; nothing is recomputed |
| `TreatmentEntry` | `{ factor: FieldPath, owns: Vec<FieldPath>, level: Vec<ResolvedValue> }` | `owns` is the sorted footprint; `level` is one `ResolvedValue` per owned leaf the cell holds, sorted by path. `ResolvedValue` already says "recorded" or "unrecorded", which the import needs |
| `RunManifest.treatment` | `Vec<TreatmentEntry>` replaces `factors`; tag `run-manifest/2` | The reader checks `owns` sorted and unique, every `level` path in `owns`, and no overlap between two entries' `owns` (`check_overlaps`) |

**Level extraction.** A footprint leaf is a leaf of `leaves_of`, so it is a path the cell holds directly, a path below a folded table (`model.id` inside the cell's `model` table; `prompt.values.a` inside `prompt.values`), or a whole reference or inline text. The one rule: take the cell value whose path is the leaf or its nearest ancestor, then descend by the remaining segments. A reference is a leaf, so its cell value is the pin the planner put there, never the `source`. This is what gives the three R01 shapes their right footprint, where a prefix rule gave the factor path.

**Reuse.** `footprint`, `leaves_of`, `check_overlaps`, `kept_whole`/`table_root` (for the descent), `ReferencePin`, `ResolvedValue`. **New helper:** one private function in `execution.rs` for the descent; nothing else overlaps it (`relative_to` on `FieldPath` is the only existing path walker and it is reused inside). `varying_paths` stays while the accessor and the import still call it (owner: `readers`).

## What the digest does

`ComparableBody`, `RawComparable`, `Comparable`, its builder, `RESERVED_ROOTS` (5 to 4 entries), `check_sources` (`("treatment", true)` row) and the `$comment` text lose the root. A skill is now a value at `skills.<name>` (its pin) and is hashed as every value is. `treatment` joins the fields outside the hash (`NUISANCE_PATHS` in `manifest/compare.rs`, which names `factors` today). The version bump is the release tooling's: `feat(schemas)!` gives `schemas@0.16.0`; I edit no `Cargo.toml`.

## Before and after (the file the BREAKING CHANGE footer carries)

```toml
# before                                      # after
[treatment]                                   [fixed]
name   = "htn-creator"                        "skills.htn-creator" = { source = "../skills", path = ".claude/skills/htn-creator", tag = "v0.4.2" }
tag    = "v0.4.2"
source = "../skills"                          # a study with no skill drops the table; one factor
                                              # may be the reference itself:
[[factors]]                                   [[factors]]
path   = "request.treatment"                  path   = "skills.htn-creator"
levels = ["a", "b"]                           levels = [{ source = "../skills", tag = "a", path = ".claude/skills/htn-creator" },
                                                        { source = "../skills", tag = "b", path = ".claude/skills/htn-creator" }]
```

The refusal message for the old form reads: ``the `[treatment]` table is retired: write `"skills.htn-creator" = { source = "../skills", path = ".claude/skills/htn-creator", tag = "v0.4.2" }` under `[fixed]` ``, filled from the retired table's own fields (the skills root is the driver's, so the message names `.claude/skills` as Claude Code's and says so).

Footer API changes: `TABLE_VALUED_PATHS` left the public API (`HELD_WHOLE_PATHS` is crate-private; `takes_reference` is the public question); `Instructions` values became `InstructionText::{Inline, Pinned}`; `ExperimentFile::{new,treatment}`, `TreatmentRef`, `TreatmentSpec`, `Comparable::treatment`, `ComparableBuilder::treatment`, `RunManifest::factors`, `RunManifestBuilder::factor`, `paths::{REQUEST_TREATMENT, TREATMENT, TREATMENT_SOURCE_PREFIX}` removed; `ExperimentFile::cells()` returns `Vec<Cell>`; `HarnessDriver::skills`, `SkillTree` removed from `candler-harness`.

## Migration by crate

| Crate | Change | Step |
|:--|:--|:--|
| `candler-schemas` | types above; `build` no longer needs a treatment (`MissingField{treatment}` goes; `ExperimentFile::new` loses its argument); `RawExperimentFile.treatment` goes but a `treatment` key, a `request.treatment` key in `fixed` or as a factor path or fill key returns `TreatmentFormRetired`; schemas regenerated; its own tests T1/T2 rewritten | 2 |
| `candler-harness` | delete `skills.rs` (`SkillTree`, archive and unpack: the core's `reference` extraction replaced them), `HarnessDriver::skills`, the default `layout` that derives from it (`layout` becomes required), `layout::from_skills` | 3 |
| `candler-harness-claude-code`, `-opencode` | `fn skills` removed; `layout` already implemented; tests at `conformance.rs`, `guard_*_driver.rs` use `layout` | 3 |
| `candler-core` resolve | delete `legacy.rs`, `TreatmentIdentityStep`, `skill_tree@1`, `Services.skills`, the `request.treatment` and `treatment` rows of `paths.rs`, `treatment_source_under`/`holds_source`, the `treatment:` arm of `is_entry`, the fallback pin in `ground_truth.rs`, `treatment_exposures`'s old branch, `image.rs::treatment_entry` | 3 |
| `candler-core` runner/jobs | delete `Levels`'s per-level resolutions (one `Resolution` and the pins remain), `treatment_levels`, `level_of_cell`, `TREATMENT_FACTOR`, `TREATMENT_FIELDS`, `reference_of`, `equal_levels`, `unresolved_level`, `JobSpec.levels`/`level_resolutions`, `session.rs::{level_of, treatment_of}`, `OrchestrateError::Treatment`, the typed-root halves of `check_facts`, `group_key` (hash the cell's `skills.*` values already in `values`), the control cell's hand-built root; **native writer**: `fresh_cells` builds `Cell`, `treatment_of` fills `CellRun.treatment`, `manifest_of` calls `.treatment(..)`; `pin_reference` folds with `legacy::reference_at` into one `Reference` constructor in `candler-schemas` | 3 |
| `candler-core` import | `ImportRulesBuilder`'s `[treatment]` translation goes, `TreatmentRule` with it; `raw.rs` stops writing `unrecorded` as a typed root; **provisional record**: one `TreatmentEntry` per `varying_paths` path, `owns` = that path, `level` = its unrecorded or recorded value (doc comment names `writers` as owner) | 3 |
| `candler-core` readers | accessor `RunManifest::factors()` (sorted union of `owns`), doc names `readers` as owner and deleter; the `treatment` arms of `compare.rs`, `blocking.rs`, `report.rs` removed (S2) | 3 |
| `candler` (CLI) | `preflight.rs` stops inserting `request.treatment`, `input_for_level` goes; `run.rs`/`resolve.rs` resolve once; `refusal.rs`/`preflight.rs` map the retired form to the new code; `ingest.rs` drops the `[treatment]` section of rules | 3 |
| Fakes of `skills()` (14) | `guard_config_check` (`Checking`), `guard_declared_inputs` (`Collecting`), `guard_harness_facts` (`FakeHarness`), `support/{job_orchestrate (2), session_rig, wiring}`, harness `conformance_shapes` (4 drivers), harness `support/mod.rs` (3): each implements `layout` for `skills.*` (`Target::Dir`) and drops `skills()` | 3 |
| Codes, docs, Python | append `config.treatment_form_retired` to `codes.toml`; mark `jobs.treatment_unset` `lifted`; re-bless contract pages; regenerate `python/candler-evaluator` models (`needs.manifest` text, the manifest model) | 2 and 3 |
| Fixtures and tests | the inventory's T1 to T12, `harness_baseline` JSON, `cell_digest.toml` and the other vectors through `gen_vectors.py` (legacy rules move to `[[reference]]`; the generator keeps the S1 oracle), golden-design (`expected.toml` labels to `skills.htn-creator`; the corpus run is gate-3 of the campaign, not mine) | 4 |

## Shims and owners

| Item | After this leaf | Owner |
|:--|:--|:--|
| `legacy.rs`, `TreatmentIdentityStep`, `treatment:` grammar, `request.treatment` translation | deleted | this leaf |
| `pin_reference` and `legacy::reference_at` | one `Reference` constructor in `candler-schemas` (takes the written fields; also accepts a tag-only value, as the import writes it) | this leaf |
| Record accessor `factors()` | kept, doc names the owner | `readers` deletes |
| The import's provisional record | kept, one factor per varying path | `writers` replaces |
| `varying_paths` | kept while the accessor's import caller needs it | `readers` removes |
| `JobSpec.references`; `sources[]` naming `experiment_file` for factor-level pins; a `ref:` entry naming a factor-level reference refused | untouched, not worsened | `writers` |

**Tag-only references.** A stored reference value may be `{"tag": ...}`. The new constructor and every reader of a stored value accept it; the schemas guard row writes one.

## Alternatives rejected

| Alternative | Why not |
|:--|:--|
| Keep `factors` beside `treatment` | Two records of one fact that disagree on a shape (R01); every reader would choose. The accessor derives the old view from the one record |
| `level` as a `{path: value}` map | Cannot say "unrecorded"; `ResolvedValue` already can and sorts the same way |
| Compute `owns` in `treatment_of` from the factors | Recomputes what `build` checked; the plan keeps it |
| Store only level indices | A manifest must stand alone for imported and moved stores (R03) |
| A `treatment_of` taking `levels` and values apart | The spec's `Cell` is the one value the planner already has; two arguments invite a mismatch |
| Leave `treatment:` as a plain path | A silent change of meaning for old plug-in fragments (S4) |

## Risk register

| Risk | Handling |
|:--|:--|
| Step 3 is the largest diff of the campaign and `cargo check` fails until it ends | One commit per spec step; scoped checks per crate while migrating; the commit of step 3 is the first that compiles the workspace |
| A verdict fixture row exists to test the typed root | Rewritten to a `skills.<name>` value; where its question was "the typed root differs", I record that row in the leaf report instead of dropping it |
| Planner collapse changes behaviour of a guard that relied on one resolution per treatment level | Guards run per crate; a red guard is reported, not edited around |
| Spend: the migration touches ~120 files | Scoped runs only; cap $10, stop and list what is left |

## Not covered

Remote reference sources; factor-level pins through the resolver (`writers`); the analysis half of G7 and the un-ignore of `red until treatment-record readers` rows (`readers`); the golden corpus run.

## Go

Awaiting the coordinator's go and rulings on S1 to S5.
