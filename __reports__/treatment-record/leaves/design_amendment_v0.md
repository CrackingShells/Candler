# Design amendment: where each row landed

Leaf `design_amendment`, branch `docs/treatment-record-design`. All rows are in `__design__/architecture.md` unless stated. Section names are the document's headings. No anchor and no invariant number changed. One heading was renamed (row 10).

## Rows applied

| # | Amendment row (plan) | Landed in | Commit |
|:--|:--|:--|:--|
| 1 | New §Terms: factor, level, footprint/owns, cell, treatment, reference, pin, block | `## Terms` (before `## Operation API`) | `docs(design): configure agents by reference` |
| 2 | `[treatment]` and "Treatment as a factor" become §Configuration by reference (form, local sources, pin, layout contract, refusals, seam) | `### Configuration by reference` (after Experiment file); Experiment file keeps one pointer bullet "References"; the top-level `treatment` field is removed from the file's field list | same |
| 3 | "a treatment condition" becomes "a condition, the same for every arm" | `### Budget` table | same |
| 4 | Relation to `[[inputs]]` | `### Configuration by reference`, bullet "References and inputs" | same |
| 5 | `treatment:<path>` becomes `ref:<config path>/<subpath>`, valid in plug-in fragments; rejected alternative withdrawn | bullet "The `ref:` grammar" in `### Configuration by reference`; `isolation.build.context` bullet in Experiment file > Agent environment; the Alternatives Considered row "Treatment layer in a plug-in's build context" is deleted; Analysis > Residuals reads `ref:` | same |
| 6 | Class table: `request.treatment` and typed root `treatment` removed; paths that take a reference | `### Agent environment and secrets`, "The configuration surface" table (new cell-value row; settings and typed-root rows lose `treatment`) | same |
| 7 | `SkillTree` becomes `HarnessDriver::layout`; `collect()` exclusions from it | `### Workspace` crate table; `### Traits (signatures only)`; "What the core owns", "The registry", "The job-start harness check" (pins of references); `### OpenCode v2` (codemode leaf wording) | same |
| 8 | Evaluators reach pins through `needs.metadata`, the record through `needs.manifest` | `## Evaluator protocol`, paragraph before "Run context"; `## Plug-ins` tag sentence now `run-manifest/2` | `docs(design): record what each run receives as its treatment` |
| 9 | `factors[]` becomes the `treatment` record; its producer; `run-manifest/2`; `sources[]` holds path, URL later | `### Run manifest`: header and field list, `comparable` (typed `treatment` removed), bullets "A reference", "Outside the hash", "`treatment[]`", "Format" | same |
| 10 | Blocks and comparisons read `record.level` and `owns`; importer `[[reference]]` and per-leaf record | `### Run manifest` > "Imported comparability classes"; `### Comparisons` (new bullet "Read from the record"); the Analysis section renamed `### The verdict over the treatment record, and the importer`; Golden corpus > "Importing the corpus" table (`comparable.values` row, new reference row, `treatment` row) and "Evaluator identity" | same |
| 11 | I6, I7, I8 | `### Invariants`; I6 reads "the configuration under test", I7 as in the gate, I8 scans every referenced tree and file; the census rule (kept I7 rule) is restated in Agent tool inventory and in the verdict section | same |
| 12 | Error model: new and lifted codes | `### Error model`: six new rows and a paragraph on the two lifted codes; names are marked proposals | same |
| 13 | README "What it is" | `README.md`, the What-it-is sentence (reflowed), line 31 and lines 64–66; purpose paragraph untouched | `docs(readme): name the agent's configuration as what is under test` |

## Findings on the spec

1. Fixed. The README check expected one changed line; the "What it is" sentence wraps over several lines and lines 31 and 64 to 66 used "treatment" in the retired sense. The check is now: the README diff touches only the What-it-is sentence and lines 31 and 64–66; the purpose paragraph is unchanged.
3. The gate quotes I6 as "the configuration under test is pinned". I6 is "Instrument pinning"; only its first sentence changed ("a checker shared by the configuration under test and the evaluator").
4. `ref:` is specified for `isolation.build.requirements`, but the document only had `treatment:` on `context`. I wrote both as the plan says; the code leaves should confirm `requirements` takes a path today.
5. `analysis.treatment_records_disagree` has no meaning in the plan beyond its name. I wrote it as "arms whose records name different factors or footprints". Confirm.
6. The spec names a section "§Import"; the importer lives in "Golden corpus > Importing the corpus". I pointed there.
7. Old statements dropped with their sections: `--set request.treatment=X` replaces every level; each level resolved once in declared order. The planner's "once per distinct reference" replaces the second.

## Eliott's go

Given on 2026-12-03, after reviewing the diff and the points raised (the imported-run I7 exemption removed, the meaning of `analysis.treatment_records_disagree`, the I6 wording, the renamed verdict heading, `ref:` on `isolation.build.requirements` to be confirmed by the resolver leaf). His words: "Go". No findings to fix.
