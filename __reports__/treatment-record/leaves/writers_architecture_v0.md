# Writers: architecture (v0)

---
type: architecture
topic: treatment-record
date: 2026-12-04
version: v0
prior-version: none
---

Leaf `writers`, depth 6, branch `feat/record-writers`, cut at 69bb9e26. Scope: `runner/**`, `jobs/**`, `import/**`, `resolve/{reference.rs,steps/image.rs,steps/reference_pin.rs}` and the resolver's entry point, their guards. Read through colgrep and direct reads of the owning files.

## Executive summary

- **Problem.** Three writers still build the treatment record around the plan: the native planner pins factor-level references after the resolver ran (so `sources[]`, `ref:` entries and `reference_pin@1` see only fixed ones), a forced resume rebuilds the record from the edited file, and the import writes a provisional record (one factor per varying path).
- **Change.** One resolution per *reference-level tuple* of `Cell.levels`; the resolver's walk (`references_in`) moves to `resolve/reference.rs`; `JobSpec.references` goes; a matched stored cell keeps its stored record; the import writes one factor per varying leaf, a reference factor owning its one-to-one value leaves.
- **Non-goals.** `readers`' files (`compare.rs`, `analysis/**`, `analyze.rs`); `report.rs::treatment_key` (named for them below); any digest.
- **Biggest risks.** Four spec defects (next section); a resolver run per tuple multiplies image work; the gate-4 agreement as worded cannot hold with `resolved`.

## Findings against the spec

| # | Finding | Evidence | Proposal |
|:--|:--|:--|:--|
| F1 | **Most of "Removes" is already gone.** `level_of_cell`, `treatment_levels`, `input_for_level`, `level_resolutions`, `JobSpec.levels`, `session::level_of`, `tracks_treatment`, `maps_one_to_one` do not exist at 69bb9e26 (manifest_v2 and `7cf87dcb` took them). Gate 2's "plans unchanged" holds trivially. What stays: `Levels` (a `Vec<&Resolution>`, now always one), `JobSpec.references`, `ReferencePins`, `cells_of` (renamed nothing, still the per-cell builder). | colgrep: zero hits for each name | Gate 2 becomes "no level is derived from a value": `fresh_cells` reads `Cell.levels` to choose the resolution. Nothing to delete beyond `Levels`' single-resolution shape and `JobSpec.references`. |
| F2 | **`maps_one_to_one` is not in `compare.rs`; the old one is in history.** It was `(treatment, level)` pairs with a bijection test (`7cf87dcb^:manifest/compare.rs:522`). | git history | Restore it in the import writer, adapted from a treatment string to the reference's level text. One place by construction. |
| F3 | **There is no "per-cell entry point" in the resolver.** `Resolver::resolve(ResolveInput)` resolves the fixed values once per experiment; factor levels never enter it. | `resolve/preflight.rs:339` | Make the entry point the existing one, called once per reference-level tuple (below). It needs `commands/{run,resolve,preflight}.rs`, outside the written scope but in no sibling's. |
| F4 | **Gate 4 cannot hold as worded when a rule carries `resolved`.** A native cell holds `skills.x` and no `resolved_skill_version`, so a native reference factor owns `{skills.x}` and the import's owns `{skills.x, resolved_skill_version}`. | `import/manifest.rs:255`; `ReferenceRule.resolved` | The one test compares `{factor, owns}` for a rule with no `resolved`, equal; a second shows `resolved` adds exactly its leaf to `owns`, and `level` holds both values. Readers must accept an import owning a superset. Confirm. |

## Model

```mermaid
flowchart LR
  F[experiment file] -->|cells: values + levels| T["tuples: levels of the factors<br/>that hold a reference"]
  T -->|"Resolver::resolve once per tuple"| R["Resolution per tuple<br/>pins in values, own source in sources[]"]
  R --> P["fresh_cells: cell.levels picks its tuple"]
  P --> M[run manifest: treatment_of, comparable, sources]
  S[stored manifest] -->|"matched cell: record as stored"| M
  I[import: cells + rules] -->|"varying leaf = factor; reference owns 1:1 leaves"| M
```

**One rule for levels.** A cell's level of every factor is `Cell.levels`; nothing compares values to find it. The tuple of a cell is its levels restricted to the factors whose footprint holds a reference path (a path that `takes_reference`, or a member of `instructions.global`). Cells with no such factor share the one resolution of today.

**Resolution per tuple.** `candler run` and `resolve` build one `ResolveInput` per distinct tuple (fixed values plus that tuple's reference values) and call `Resolver::resolve`. The existing steps then do the work for every reference alike: `reference_pin@1` pins it and writes `sources[]` with the reference's own source; `ref:` build entries (`image.rs::entry_pinned`) find it in the values of that tuple's resolution; ground truth scans it. Pins are shared through the one `PinStore`, so a reference is extracted once however many tuples hold it (planner_cli's efficiency gate keeps). `runner/references.rs`' pre-pass (`pin_references`, `written_references`, `PinnedReference`, `replace_in`, `Levels::pinned`) is deleted; `repin` reads pins from the resolutions' values and `sources[]`, as `held()` already does for the resolver's pins.

**One walk.** `references_in` moves from `runner/references.rs` to `resolve/reference.rs`, and `reference_pin@1` calls it instead of stopping at `takes_reference(path)`, so a member of a whole `instructions.global` table is pinned by the resolver too.

**JobSpec.** `references` goes; `resolution` becomes `resolutions` with the tuple key beside each, so an old spec (key `resolution`, or `references`) is refused by `deny_unknown_fields`, with a test beside the existing one. `cells_of` picks the cell's resolution by its tuple (today it reads `spec.resolution`), and `sources_of` therefore needs no `experiment_file` fallback for a reference.

**Resume.** `Stored` gains the manifest's `treatment`; `plan_runs` takes a matched cell's record from the stored cell and a fresh one's from `treatment_of`. A forced resume never recomputes it; guard first (edit the file's level text between invocations, record unchanged), seen red.

**Import.** `varying_paths` over the cells gives the leaves. A leaf that is a reference rule's path is a reference factor; every other varying leaf that `maps_one_to_one` onto a reference's levels is owned by it (including `resolved`'s leaf); each remaining varying leaf is its own factor owning itself. `level` holds the values at the owned leaves. `provisional_record` is deleted.

## Reuses, deletes, rejected

| Reuses | Deletes | Rejected |
|:--|:--|:--|
| `Cell.levels`, `treatment_of`, `Resolver::resolve`, `PinStore`, `entry_pinned`, `repin`'s `held` | `JobSpec.references`, `ReferencePins` pre-pass, `Levels` as a vector, `provisional_record` | A resolver run per cell (a cell has no more reference levels than its tuple); a second `ref:` lookup in the planner; keeping `JobSpec.references` as a cache (a second way to hold one fact) |

## For readers and the coordinator

- `report.rs::treatment_key` (readers' file): still keys arms by typed treatment strings; replace with `TreatmentEntry` levels.
- `ReferenceRule.resolved` leaf stays a value leaf in the cell; only `owns` changes.

## Questions

1. Confirm F4 (gate 4 compares without `resolved`; import may own a superset).
2. Confirm I may edit `crates/candler/src/commands/{run,resolve,preflight}.rs` (F3); none is a `readers` file.
3. Confirm one resolver run per tuple (image build and plugin-environment checks repeat per tuple; the pre-manifest_v2 design did the same per treatment level).
