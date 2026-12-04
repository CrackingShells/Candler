# Analysis factors — Open Question: what a run records about its factors (v0)

Date: 2026-12-03

---
type: open-question
question: What must a run manifest record about each factor so that analysis reads ownership and levels instead of rebuilding them?
domain: code
date-opened: 2026-12-03
status: open
spawned-from: __reports__/analysis-factors/00-findings_factor_ownership_v0.md (the htn-creator-eval P2 bug, `analyze --experiment` refusing a treatment A/B)
closure-type: both
---

## The Question
What must a run manifest record about each factor so that every analysis reader reads ownership and levels instead of rebuilding them?

## Handoff Contract
- Receiving agent is asked to: plan the redesign in a plan-mode session. Choose what the record keeps, design the one core reader that analysis, blocks, the verdict and `--experiment` all go through, and write the guards (designing-tests) and the design amendment. The roadmap is authored only after Eliott approves the plan.
- Receiving agent must NOT: land an interim fix of `analyze --experiment`, define a level or an overlap by path prefixes again, or rename "treatment" before [00-open_question_treatment_term_v0.md](00-open_question_treatment_term_v0.md) is decided.

## Context

### What happened
| Date | Event |
|:--|:--|
| v0.20.0 | htn-creator-eval P2 probe: `analyze --experiment` refuses a `request.treatment` A/B whose levels differ only in `tag` (`analysis.experiment_disagrees`). Plain `analyze` works, and the probe uses it |
| 2026-12-03 | A probe on main ([00-findings_probe_factor_shapes_v0.md](00-findings_probe_factor_shapes_v0.md)) shows that 3 of 5 factor shapes break, not just the treatment |
| 2026-12-03 | A fix that read "level = everything under the path" was built, reviewed adversarially, and **scrapped**: it contradicts the file's footprint ownership ([00-findings_factor_ownership_v0.md](00-findings_factor_ownership_v0.md)). Eliott: no fix that the redesign would immediately supersede |

### What is already known
| Fact | Source |
|:--|:--|
| Every cell leaf has one owner, `fixed` or one factor. A factor owns the leaves its levels fill (its footprint) | `ExperimentFile::build`, execution.rs 1333-1360 |
| The plan knows each cell's level of each factor and each footprint, and the manifest keeps only `factors: Vec<FieldPath>` | execution.rs:2818 |
| Blocks are the other factors' levels and need no record of their own | A:1383 |
| The verdict needs each factor's footprint, and comparisons need each run's levels | I7 A:1592, A:1387 |
| The treatment factor's levels resolve into the typed root `treatment`, not into `values` | A:290-297, A:1179 |
| An import has no file. It reconstructs factors from varying leaves, collapsing the treatment paths | A:1467, `import/manifest.rs:212` |
| Factors are not in the cell digest, so golden and parity digests do not depend on them | `Comparable` digest (A:1165) |
| The store's job directory holds a `JobSpecFile` with the run spec | A:395 |
| AGENTS: each consumer input has one reader below every surface, and a second, more lenient reading is a defect | `AGENTS.md:15-16` |

### Guard rows already shown to bite on main (worth reusing)
Three rows: shapes i (treatment table levels differing in tag), ii (`model {id, effort}`) and iii (`prompt.values.a`). Each is run through the binary with `World`, with `integrity` set to valid. All three went red on base for their stated reasons. Rows to add, because the scrapped attempt passed them wrongly:
- a `fixed` key under a factor's path;
- nested factor paths that the file admits (`model` + `model.endpoint`);
- an undeclared key differing beside a declared one in a held table (`{a:1, b:2}` vs `{a:2, b:3}`).

## Option Landscape

### Option A — Record each run's level per factor
- Description: each manifest factor entry becomes `{path, level}`: the level index plus the level as written. For the treatment factor, that is the treatment table without `source`.
- Benefit: comparisons, blocks and labels read the level directly. `--experiment` compares the file's levels with the recorded ones.
- Cost: the verdict still needs footprints, rebuilt with `Level::fills(path)` on the recorded level. That makes `fills` a public core-reachable function.
- Unknown: what an import writes as the level when it groups nothing, and whether a per-run index survives an experiment edited between jobs.

### Option B — Record each factor's footprint
- Description: each manifest factor entry becomes `{path, leaves}`, the leaves it owns. A run's level is then read from `comparable` at those leaves.
- Benefit: the verdict becomes a set test against recorded footprints, with no prefix rule.
- Cost: the footprint is the same in every run of a job, so it is repeated in every manifest. The level must still be assembled from the leaves, and a folded table-valued root (`prompt.values`) has no leaf entry in `comparable`.
- Unknown: how a footprint names a key inside a folded table, and how an import, which has only leaves, writes footprints.

### Option C — Record both
- Description: `{path, leaves, level}` per factor.
- Benefit: every reader reads and none derives: verdict from `leaves`, comparisons and blocks from `level`.
- Cost: the largest schema change, and two fields that must agree, which needs a reader that refuses a manifest where they do not.
- Unknown: whether the agreement check is itself a second reading of the declaration.

### Option D — Analysis always reads the file's own functions
- Description: the manifest is unchanged. Analysis takes the experiment from the job's `JobSpecFile` (or `--experiment`) and maps runs to cells by cell digest. The file's own `cells()`, `fills` and footprints are the only reader.
- Benefit: no manifest schema change, and one reader by construction: the file's code.
- Cost: analysis depends on the job directory. Imports and hand-built stores have no file, so they need a separate path.
- Unknown: whether `JobSpecFile` keeps the whole experiment (factors and levels) or only the planned cells, and whether a store moved without its `jobs/` stays analysable.

## Comparison

| Option | Schema change | Readers left deriving | Import story | Fit with "one reader below every surface" | Cost to learn more |
|:--|:--|:--|:--|:--|:--|
| A | manifest factors entry | verdict (via `fills`) | must invent a level per varying leaf | good if `fills` is the one function | low: read `fills`, the import writer |
| B | manifest factors entry | comparisons, blocks (assemble level) | natural, since leaves are what it has | good for the verdict, weak for levels | medium: folded-root naming |
| C | manifest factors entry, two fields | none | writes both from leaves | best, unless the agreement check is a second reader | medium |
| D | none | none for native, all for imports | unchanged, separate path | good for native, two paths overall | low: read `JobSpecFile` |

*What this table does not settle:*
- Whether imported and native stores must give the same factors for the same experiment. G12 of m6a says yes for treatment and value levels, and no option keeps that for table levels without a choice.
- How a breaking manifest schema change is versioned on the `schemas@` line.
- The term "treatment" in the new field names.

## What Would Close This Question
[Both]: an architecture report that picks one option. It must name, for each reader in the findings table, where the reader then reads from. It must show the guard rows above red on base and green on the design (as a plan), and it must be approved by Eliott in plan mode.

## Next Step to Reduce Uncertainty
Read what `JobSpecFile` and the import writer can supply (closing Option D's and Option A's unknowns), then write the architecture report.
