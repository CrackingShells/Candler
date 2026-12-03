# Planner and CLI: architecture (v0)

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

Leaf `planner_cli`, depth 4, branch `feat/reference-planner`. Scope: `runner/**`, `jobs/**`, `commands/{preflight,run,resolve,refusal}.rs`, their guards, `codes.toml`. Read through colgrep and direct reads of the owning code; the depth 3 reports read.

## Executive summary

- **Problem.** A reference that is a factor level lives only in the experiment file's cells, never in a `Resolution`, so no `reference_pin@1` ever sees it. The planner keeps such a cell's raw `{source, path}` table, the drivers' reader cannot read it, and the supervisor, which runs in a separate process, has no `PinStore`. Skills are still archived per cell from `treatment_source`.
- **Change.** One pre-pass pins every distinct reference of the plan through the one `PinStore`. The result (`ReferencePins`) is persisted in the `JobSpec`. The planner swaps raw tables for pins and refuses the unlaid and the duplicate. Staging places each pin's extraction at the driver's `layout`. `group_key` reads the pins from the values.
- **Non-goals.** `Cell.levels`, `Plan.footprints`, the typed `treatment` root, the shim (`manifest_v2`, `writers`).
- **Biggest risks.** Three spec defects (below), of which F1 blocks gate 5 as written, and the supervisor's second pin.

## Findings against the spec (need the coordinator's ruling)

| # | Finding | Evidence | Proposal |
|:--|:--|:--|:--|
| F1 | **Gate 5 (a no-skill study runs through the binary) cannot go green in this leaf.** Two required-treatment checks sit in `candler-schemas`, which `manifest_v2` owns: `ExperimentFile::build` refuses a file with neither `[treatment]` nor a `request.treatment` factor (`MissingField{treatment}`), and `ComparableBuilder::build` demands the typed `treatment`. G7 in `guard_analyze.rs` is red for exactly this. | `candler-schemas/src/execution.rs` (`build`, about line 1468; `ComparableBuilder::build`, about line 2548) | Gate 5 is met here as: references at `instructions.global.claude-code` and `skills.<name>` as factor levels plan, stage and run through the binary **with the old `[treatment]` still present** (the shim). The no-treatment half stays red in G7 until `manifest_v2`. The report will name it. |
| F2 | **Gate 1's evidence ("one `reference_pin@1` per distinct reference") is not reachable for factor-level references.** `fresh_cells` already drops resolution values that overlap a cell's own values, and the resolver never sees a factor level. Fixed references and treatment levels do run the step once per resolution. | `runner/plan.rs::fresh_cells` (`values` build), `resolve/steps/reference_pin.rs` (reads `ctx.values`) | Evidence is the shared extraction: after planning, `PinStore::held(pin)` returns one `Arc<Pinned>` (`Arc::ptr_eq`) for every cell that holds an equal reference, and the number of distinct extractions equals the number of distinct references. No counter is added to `PinStore`. |
| F3 | **The supervisor is a detached process** that reads the `JobSpec`, plans again under the experiment lock and builds `Runtime`. The CLI's `PinStore` does not cross to it. | `jobs/model.rs::JobSpec`, `jobs/orchestrate/mod.rs` | `JobSpec` gains `references` (below). The supervisor pins each distinct one once into its own store and checks the digest against the recorded pin (a changed tree is refused). This is a second pin of each reference, one per process; each is once per distinct reference. |
| F4 | **R1 "in the `refuse_unanswered` pattern" cannot return a `DriverError`**: the type and its code table are `candler-harness`, outside the boundary. | `candler-harness/src/driver.rs`, `resolve/paths.rs::refuse_unanswered` | A `PlanError::ReferenceNotLaidOut{path, harness}` with a row in `runner/refusal.rs`; the check is a function beside `refuse_unanswered`, called at the same place in `fresh_cells`. |

## Current state (what the code holds)

| Piece | Where | Fact |
|:--|:--|:--|
| One resolution per treatment level | `commands/run.rs`, `resolve.rs`; `plan.rs::Levels`, `treatment_levels`, `level_of_cell` | The CLI resolves once per declared treatment level, through `services.resolver`, so the one `PinStore` of `M2bServices.pins` already shares a fixed reference and a treatment level across resolutions. |
| Cell assembly | `plan.rs::fresh_cells` | Cell values come from `file.cells()`; resolution values that overlap them are dropped. A reference table at a factor path therefore stays raw (relative `source`, no pin). Then `agent_config::instructions` and `refuse_unanswered` run on the cell. |
| Equal-pin refusal | `fresh_cells` (`reference_of`, `equal_levels`) | Only between treatment levels, over the typed `treatment` root. |
| Staging | `exec/mod.rs::{stage_cell, skill_files}`; `CellRun.treatment_source` | Per cell, `git archive` of the treatment's skill tree through `driver.skills()`; the collision check against `prepared.files` is in `stage_cell`, with no test. |
| Where `Runtime` and `CellRun` are built | `jobs/runtime/session.rs::serve` and `jobs/orchestrate/session.rs::cells_of` | `cells_of` takes `treatment_of(level)?.source` per cell. |
| `group_key`, `files_digest` | `jobs/orchestrate/config.rs` | The key hashes the driver plan's files and the serialised typed `treatment`. The skill's files are not in `staged: &Plan`, so the treatment string stands for them. |
| `--set` reference | `reference_pin@1` joins `config.cwd` through `reference::absolute` | `request_settings` routes only `request.treatment` through `relative_to`. |

## Proposed state

```mermaid
flowchart TD
  F[experiment file: fixed refs, factor-level refs] --> C[CLI: collect distinct references]
  S[--set refs] --> RS[request_settings: FileValues::relative_to cwd]
  RS --> R[resolver per treatment level: reference_pin@1 -> PinStore]
  C --> P[pin_references: relative_to experiment dir, PinStore::pin once each]
  P --> RP[ReferencePins: written reference -> pin]
  R --> L[Levels: resolutions]
  RP --> PL[planner: fresh_cells swaps raw table for pin, R1, equal-pin refusal]
  L --> PL
  PL --> JS[JobSpec: levels + references]
  JS --> SV[supervisor: re-plan from the spec]
  SV --> RT[Runtime.pins: PinStore, each reference pinned once, digest checked]
  RT --> ST[stage_cell: pin -> held -> layout Target -> files]
  ST --> GK[group_key: pins read from comparable values]
```

### 1. Collect and pin once (`runner/plan.rs`, called by `run.rs` and `resolve.rs`)

`pin_references(file, dir, &PinStore) -> Result<ReferencePins, PlanError>` (async): walks the distinct raw tables of `file.cells()` at paths where `takes_reference` holds, applies the location rule through `FileValues::relative_to(dir)` (the one used for `request.treatment`; no second join), and calls `PinStore::pin` for each distinct one. `ReferencePins` is a small ordered map `Reference -> ReferencePin`, serialisable, held in `JobSpec.references` (`serde(default)`, skipped when empty, so an old job spec reads unchanged).

`Levels` and `plan_runs` take it as one extra borrowed argument; `PlanCtx` does not change. `fresh_cells` swaps each raw table for `ResolvedValue::recorded(path, pin)`; the `sources[]` entry for the pin is the reference's absolute `source` as `derived_from(reference_pin@1)`, matching what the step records for a fixed reference.

### 2. Generalised equal-pin refusal

For each factor whose levels are references, two levels whose pins are equal are refused with the existing `equal_levels` plan error (reworded over "reference", still `PlanError::Cell`); the treatment-level check stays untouched until `writers`. A tag and the commit it names give one pin, so they are caught.

### 3. R1 (`PlanError::ReferenceNotLaidOut`, code `config.reference_not_laid_out`)

In `fresh_cells`, in the driver block next to `refuse_unanswered(driver, &view)`: for each value at a `takes_reference` path, `driver.layout(path)`:

| `layout` | Verdict |
|:--|:--|
| `Some(Target::Dir)`, value is a directory reference | laid out |
| `Some(Target::File)`, value is a directory reference | refused (same code, "a directory at a file target") |
| `Some(Target::Dir)`, reference is a file | refused (a file cannot be a skill directory) |
| `None` and `names_another_harness(path, own_id)` | unused, as today |
| `None` otherwise | refused |

The kind (file or directory) is read from the extraction, `PinStore::held(pin)` then `Pinned::root().is_dir()`; `ReferencePins` stays serialisable and holds pins only. Both the CLI plan and the supervisor's re-plan own a store. R1 is written first and seen red on the base.

### 4. Staging (`runner/exec/mod.rs`)

`Runtime` gains `pins: Arc<PinStore>`; `skill_files` is replaced by `reference_files(rt, comparable)`: for each value of `comparable.values()` at a `takes_reference` path holding a pin, `driver.layout(path)` gives the `Target`, `rt.pins.held(pin)` the extraction, and the files are read from `Pinned::root()` into `PreparedFile`s at the target's `FileRoot` and `RelPath` (a `File` target gets one file; a `Dir` target its tree). An instruction pin at a path the harness renders inline is not staged here (the driver renders inline text only). `stage_cell`'s collision refusal then compares these with `prepared.files`; the test stages one laid-out skill against a rendered file at the same path. `CellRun.treatment_source` and the `git archive` path are removed for the reference route. The old `[treatment]` form keeps its shim: its skill tree arrives as a pin at `skills.<name>` through `TreatmentIdentityStep`, so it stages through the same function and `skills()` is no longer called by the runner (callers left: the resolver's shim, `manifest_v2`'s).

In the supervisor, `serve` builds the `PinStore` and `Runtime.pins` before staging: for each recorded `Reference` it calls `pin`, compares the digest with the recorded pin, and refuses with `config.reference_changed`-style detail through the existing job refusal if it differs (code to be chosen with the contract table; one new row at most). A fixed reference or a treatment-level pin has its source in the level's `sources[]` and is rebuilt from `{source, path, commit}`.

### 5. `group_key` and `files_digest`

Both read the pins from the values: the digest input is the sorted `(path, pin)` pairs of the cell's values at `takes_reference` paths, replacing the serialised typed `treatment` as the stand-in for the skill's content. `comparable.treatment()` is still hashed too for the old form's name, until `writers`.

### 6. `--set` references (gate 3)

`request_settings` sends `--set` values at `takes_reference` paths through `FileValues::relative_to(cwd)`; the `config.cwd` join in `reference_pin@1` and `reference::absolute` are deleted. The test: a `--set` reference and a file reference at the same directory give one pin (the resolver leaf's `the_set_route_and_the_file_route_give_one_pin` is the starting point, moved to the CLI side).

## Contracts and invariants

- I-a. Every distinct `Reference` of a plan is pinned once per process; every cell and reader of that process shares the one `Arc<Pinned>`.
- I-b. After `fresh_cells`, no cell holds a raw reference table at a `takes_reference` path.
- I-c. A reference with no layout is refused at planning, before any run; another harness's unused instruction text is not refused.
- I-d. Staging writes only what a pin's extraction holds at the driver's target, never a tree archived per cell.
- Error model: refusals keep one code each; planning errors are `PlanError`, staging errors `ExecError`.

## Reuses, removes

| Reuses | Removes |
|:--|:--|
| `PinStore`, `Pinned::{root, dir_at}`, `reference_pin@1`, `FileValues::relative_to`, `HarnessDriver::layout`, `names_another_harness`, `stage_cell`'s collision refusal, `equal_levels`, `check_facts` (moved-tag replay) | `skill_files` and its `git archive`, `CellRun.treatment_source`, the `config.cwd` join and `reference::absolute` |

New items, each with a reason: `ReferencePins` and `pin_references` (the one place factor-level references are pinned), `Runtime.pins`, `PlanError::ReferenceNotLaidOut` with its row, `JobSpec.references`. A file reader over an extraction is one function in `exec` (no existing one reads a tree into `PreparedFile`s; `BuildContext::walk` is reused for the walk).

## Alternatives considered

| Option | Why not |
|:--|:--|
| Resolve once per distinct reference level through the resolver (generalise the treatment loop) | Runs the whole step list (image id, ground truth) per reference level and multiplies resolutions in the `JobSpec` for no gain; it also keeps the index-by-level scheme that `writers` deletes. |
| Pin inside `plan_runs` (async planner with a store in `PlanCtx`) | The planner is sync and called twice, in two processes; a persisted pin list makes the re-plan deterministic and lets the supervisor check the digest. |
| Keep the CLI's extraction alive for the supervisor (scratch dir in the job directory) | Leaves a copy of every tree per job on disk, and does not verify the tree has not changed. |

## Risk register

| Risk | Mitigation |
|:--|:--|
| The supervisor's re-pin reads a tree that moved since planning | digest compared with the recorded pin; refused with its own detail |
| A source with no commit is read as it stands and changes between processes | same digest check; this is already the case for a pinless treatment |
| `JobSpec` change breaks reading an old job | `references` is `serde(default)`; test with a spec without it |
| `Runtime` gains a field and every test rig must build it | one constructor change in `support/job_orchestrate.rs`, `session_rig.rs`; scoped suites run |
| R1 refuses a path the old form used (`skills.*` for a harness with a `skills()` but no layout row) | `layout`'s default derives from `skills()`; `guard_golden_design` and the old-form guards run unchanged |

## Questions for the coordinator

1. F1: accept gate 5 as "references as factor levels run with the old `[treatment]` present", the no-treatment half left to `manifest_v2`?
2. F2: accept `Arc::ptr_eq` of the shared extraction as gate 1's evidence?
3. F3: accept `JobSpec.references` and the supervisor's second, digest-checked pin?
4. F4: accept `PlanError::ReferenceNotLaidOut` in place of a `DriverError`?
5. R1 file-versus-directory kind: the planner reads the kind from `PinStore::held`, which exists only where a store does; both the CLI plan and the supervisor re-plan have one.

## Go

Go given by the coordinator (2026-12-03). Coordinator rulings:

- F1 accepted. Gate 5 is `instructions.global.claude-code` references as factor levels, planned, staged at the instruction-file layout and run through the binary, beside the `[treatment]` table `build` still requires. The no-skill run half moved to `manifest_v2`; G7 stays ignored.
- F2 accepted. Evidence is `Arc::ptr_eq` of `PinStore::held(pin)` across cells sharing a reference, and one extraction per distinct reference. No counter on `PinStore`.
- F3 accepted, with two conditions. (a) The supervisor's digest check reuses `runner/plan.rs::check_facts`. (b) The supervisor's references are derived from `JobSpec.resolution` and `levels` (resolved values and `sources[]`); `JobSpec.references` is added only if those cannot give them, with the reason in the leaf report. If `levels` is generalised to reference levels, it is done in place, with no parallel list.
- F4 accepted: `PlanError::ReferenceNotLaidOut`, a row in `runner/refusal.rs`, `config.reference_not_laid_out` appended to `codes.toml`, contract pages re-blessed in this branch.
- Q5 accepted: `Pinned::root().is_dir()`.
- Binding: the pre-pass calls the same `PinStore::pin`, the same `relative_to`, and maps `PinError` through the same `ReferenceRefusal` codes (one cause, one code); no second pinning path. The `--set` route through `relative_to(cwd)` and the deletion of the `config.cwd` join and `reference::absolute` happen in one commit, tests moved or adapted. If the shim's pin at `skills.<name>` covers what the typed treatment string adds, the string leaves the `group_key` hash now; otherwise it stays, with `manifest_v2` named as its owner.
