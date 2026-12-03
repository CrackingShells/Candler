# Analysis factors — Findings: the record drops factor ownership (v0)

Date: 2026-12-03

---
type: findings
topic: analysis-factors
date: 2026-12-03
version: v0
prior-version: none
key-metric: readers that rebuild a factor's ownership from its path: 6 (prior: N/A, delta: N/A)
decision-required: confirm
---

## Headline Result

metric: readers that rebuild, from paths, what the plan knew about each factor
value: 6, each breaking a different factor shape
unit: readers
prior: N/A (first run)
direction: new

The experiment file gives every value of a cell exactly one owner, either `fixed` or one factor. The plan knows each cell's level of each factor. The run manifest keeps only the factor **paths**, so every analysis reader has to guess ownership and levels from paths and values. Each guess written so far breaks a different shape. An attempt to fix this with one more path-based guess was written, reviewed and scrapped on 2026-12-03 (see the table "What a path-based reading gets wrong"). The bug reported from htn-creator-eval stays open, and plain `analyze` is the workaround.

## Results Tables

### The concepts, as the file and the design define them
| Concept | Defined at | What it is | Relation to the others |
|:--|:--|:--|:--|
| Owner | `ExperimentFile::build`, `crates/candler-schemas/src/execution.rs` 1333-1360 | `fixed`, or one `[[factors]]` entry | Every leaf of a cell has exactly one owner |
| Factor | the file's `[[factors]] {path, levels}` (`Factor`, execution.rs:1000) | an owner with ordered levels | Its **footprint** is the set of leaves its levels fill (`Level::fills`, execution.rs:867; `footprint`, 1567). The path is only where the levels are written |
| Level | file | the values a factor writes on its footprint in one cell. A scalar, or a table that fills the values under the path (A:263) | A cell holds one level of every factor |
| Overlap | `check_overlaps`, execution.rs:1578 | two footprints share a leaf, or one leaf lies below another | Refused. Nested factor **paths** are admitted: `model` with levels `{id, effort}` plus a factor at `model.endpoint`, or `fixed model.endpoint` plus a factor `model` |
| Cell | `cells()` | the cartesian product of the factors' levels, plus `fixed` | What a run executes, and what `comparable` records |
| Treatment (skill) | `[treatment]`, typed root `treatment {name, tag?, commit?}` (A:1179) | the checkout under test. Every experiment must name one (`MissingField { field: "treatment" }`, execution.rs:1322) | In the cell digest |
| Treatment factor | `request.treatment` (A:290-297) | the one *setting* a factor may vary. Its levels are whole treatments, and they resolve into the typed root, never into `values` | A factor whose footprint is a typed root instead of value leaves |
| Block | analysis, A:1383 | for a comparison of factor F, the levels of the other declared factors | Not a separate concept: the other factors, seen from F |
| Comparison | A:1387 | one per (declared factor, pair of its levels) | Needs each run's level of each factor |
| Comparability verdict | I7 (A:1592), refusal A:1623 | arms may differ only on leaves that declared factors own | Needs each factor's footprint |

### What the plan knows and what the manifest keeps
| Fact about a factor | Known at plan time | Kept in `RunManifest` (execution.rs:2818) |
|:--|:--|:--|
| Its declared path | yes | yes, `factors: Vec<FieldPath>` |
| Its footprint (owned leaves) | yes, computed for `check_overlaps` | **no** |
| Which level this run holds (index, or the level as written) | yes, the cell is built from it | **no** |
| The treatment level as written (`source`, the tag before resolution) | yes | no. Only the resolved `treatment {name, tag, commit}` is kept, and `source` never enters the record |
| The cell's values | yes | yes, `comparable` (typed roots plus `values`, with table-valued paths folded) |

### The readers that rebuild ownership, and the shape each breaks
Shape numbers are the rows of [00-findings_probe_factor_shapes_v0.md](00-findings_probe_factor_shapes_v0.md).

| Reader | Location on main | Rule it applies | Shape it breaks |
|:--|:--|:--|:--|
| `experiment_factors` (`analyze --experiment`) | `crates/candler/src/commands/analyze.rs:140` | factors = `varying_paths(cells)`, the differing leaf paths | i, iii |
| `varying_paths` (and its doc, "a manifest's factors are exactly these") | execution.rs:1808 | the same | The doc is false for live runs, which record declared paths (`session.rs::cells_of`, 555) |
| `check_factors` | `crates/candler-core/src/analysis/report.rs:926` | refuses a recorded factor that is a strict prefix of a differing path, to protect `level_of` | ii |
| `level_of` | `crates/candler-core/src/analysis/blocking.rs:156` | level = the value at the factor's exact path | ii (null levels, hidden by the refusal), iii |
| `factors_between`, `declared_covers`, `treatment_explains` | report.rs:615, `manifest/compare.rs` 342, 381 | prefix tests, with an ad hoc `request.treatment` → `treatment` mapping in each | iii (the pair counts as "not one factor") |
| `declared_factors` (import) | `crates/candler-core/src/import/manifest.rs:212` | varying leaf paths, plus a collapse of the treatment paths | cannot group `model.id` and `model.effort` into one table-level factor. This is a real limit: an import has no file |

The planner also keeps its own copies: `treatment_levels`, `is_treatment_leaf`, `level_of_cell` and `overlaps` (`crates/candler-core/src/runner/plan.rs` 440-566). They read the file, not a record, so they produce no wrong output, but they are another definition of "which factor is the treatment".

### What a path-based reading gets wrong (the scrapped attempt)
The scrapped attempt defined a level as everything the comparable holds under the factor path. It added one `manifest::factor` module, an overlap refusal on declared paths, and a held-table arm in the verdict. An adversarial review, with mutations run one at a time, found:

| Rule tried | Counter-example | Effect |
|:--|:--|:--|
| level = everything under the path | `model` factor in a file whose `fixed` sets `model.endpoint` | The fixed endpoint appears inside every level and label. A value with embedded credentials would print |
| overlap = one declared path prefixes another | `model {id, effort}` + factor `model.endpoint`; `prompt.values {a}` + factor `prompt.values.b` | Refuses stores of files that `check_overlaps` admits |
| held-table arm: a difference at `prompt.values` is accounted for when the factor `prompt.values.a` differs | arms `{a:1, b:2}` vs `{a:2, b:3}`, declared `prompt.values.a` | Reported `Comparable` although `b` differs and is undeclared. This regresses I7, and no guard caught it |
| one parameterised CLI guard over shapes i-iii | the same rows | It went red on base for each shape, so the rows are worth keeping. Its oracle filtered levels to the keys the file writes, so it could not see the fixed endpoint |

## Observations

| Signal | Baseline / Expected | Observed [source] | Interpretation |
|:--|:--|:--|:--|
| Ownership in the record | analysis reads what the plan decided (AGENTS: one reader per consumer input) | only paths are persisted [execution.rs:2818] | **The root conflict.** Every reader is a second reading of the declaration, which AGENTS calls a defect |
| Where the split began | one definition | `2f52e9dc` (2026-11-05) defined factors as varying leaf paths; `cccf2c51` (2026-11-06) made live runs record declared paths; analysis (`bc6d5701`, `dc453814`, 2026-11-12) was built on the varying reading; m6a patched `request.treatment` into each reader one by one [git log] | Each patch fixed one shape. `--experiment` was never patched, and that is the bug |
| Blocks | a concept of their own? | A:1383 derives them from the other factors' levels [design] | Blocks need no record of their own, only each run's levels |
| "Treatment" | one meaning | the skill checkout (`[treatment]`, mandatory) and the design-of-experiments sense: I7 "declared treatment factors", A:244 "a treatment condition" [design] | See the open question on the term |
| README "the factors that vary" | the factors the experimenter varies | read in code as "the leaves where cells differ" [`varying_paths` doc] | Plain English that was over-read |

## Charts & Visualizations

```mermaid
flowchart LR
  F["experiment file<br/>factors: path + levels"] --> P["plan<br/>footprint per factor<br/>level per cell"]
  P -->|"keeps"| M["run manifest<br/>factors: paths only<br/>comparable: values"]
  P -.->|"drops"| X(("footprints<br/>level per run"))
  M --> R1["analyze --experiment<br/>varying_paths"]
  M --> R2["check_factors<br/>prefix rule"]
  M --> R3["level_of<br/>exact path"]
  M --> R4["verdict<br/>prefix + treatment map"]
  I["import<br/>no file"] -->|"varying leaves"| M
```
*Caption: what the plan knows reaches the manifest only as paths. Each reader on the right rebuilds the dropped part by its own rule.*

## Contradictions & Surprises
- The design's own example of a table level (`model` with provider settings, A:263) is the shape that analysis refuses.
- `request.treatment.tag`, which `--experiment` says the file declares, cannot be written as a factor path at all (`experiment.unknown_path`).
- The comparability verdict, the safeguard against undeclared differences, was the easiest thing to weaken without any guard noticing.

## Steering Questions
- [now] Confirm the direction: the record keeps what the plan knows about each factor, and analysis stops rebuilding it. The design is in [00-open_question_factor_record_v0.md](00-open_question_factor_record_v0.md).
- [now] Confirm that no interim fix lands. The `--experiment` refusal stays until the redesign, with plain `analyze` as the workaround.
- [next run] Decide the term "treatment" before the record's field names are fixed. See [00-open_question_treatment_term_v0.md](00-open_question_treatment_term_v0.md).
- [later] Import parity for table levels: once a native run records levels, can an import record one factor per varying leaf and say so, or must the two agree?

## Pointers
- `crates/candler-schemas/src/execution.rs` 867, 1000, 1312-1362, 1567-1600, 1808, 2818
- `__design__/architecture.md` 244, 259-297, 1165-1180, 1383-1394, 1467, 1592, 1623
- `AGENTS.md`: the integrity rules (one reader per consumer input)
- [00-findings_probe_factor_shapes_v0.md](00-findings_probe_factor_shapes_v0.md)
