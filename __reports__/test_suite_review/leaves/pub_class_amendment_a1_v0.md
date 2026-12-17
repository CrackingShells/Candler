# Amendment A1 of the pub classification: the job rigs, and the gates level 1 overtook

Gap analysis for `__roadmap__/pub-classification/`, written by the coordinator at the close of level 1 (2026-12-18). It records why the roadmap gains one leaf and why the open leaves' gates change.

## Problem statement

Level 1 found that a set of guards cannot be routed by any single leaf. These are the real-Docker e2e guards and several `tests/it` guards. They build the isolation, supervision, job and runner objects by hand, through shared rigs in `crates/candler-core/tests/it/support/`:
- `job_orchestrate.rs` (944 lines);
- `wiring.rs` and `harness_facts.rs`;
- the `run_plan`, `job_store` and `gateway` support;
- `controls_e2e_runs`.

The `candler` crate's `guard_cli_e2e` does the same. These rigs reach items of four groups at once. The criterion makes those items internal, but no leaf owning one group can rewrite a rig that the other three groups also use. Two rulings also overtook the gates the plan was written with:
- Eliott's D2 ruling lets a guard move into the lib binary, real-Docker ones included.
- The campaign now narrows unused `pub` items too.

## Evidence

- **`isolation_container`**
  - It held 27 of its 44 items `pub`, each marked "held: rigs".
  - Six real-Docker guard files depend on the rigs: `control_e2e`, `create_e2e`, `gateway_e2e`, `mcp_tools_e2e`, `preflight_e2e` and `supervision_gates_e2e`.
  - `guard_cli_e2e` lives in a crate that cannot reach `pub(crate)` items.
  - Source: `pub_class_isolation_container_v0.md`, "Held `pub`".
- **`inputs`**
  - It held `Pinned` and `PinStore::held`. Their guard shows one pin extraction shared by every cell, through the `run_plan` rig. No operation shows that sharing.
  - It found that a test file using a harness driver crate cannot move into the lib, because the driver links a second `candler_core`.
  - Source: `pub_class_inputs_v0.md`, third pass.
- **The rulings**
  - D2: Eliott, 2026-12-17, "Move into crate".
  - D1: "Public, documented".
  - The unused-item ruling, made by the coordinator during level 1.
  - These contradict three things the open leaves still say: "no real-Docker guard is moved", "unused `pub` items are out of scope", and the close's exact-listing gate for `.config/e2e-guards.txt`.

## Root cause

The plan sized each leaf by the `src/` group it owns. It treated the shared test rigs as files in which each leaf edits only its own tests (F4). But a rig is not a set of separable tests: it is one object graph built across groups. F3 also assumed no e2e guard would move, and D2 reversed that.

## Impact

- **Scope.** The rigs, and every item held for them by any leaf: `isolation_container`'s 27, `inputs`' 2, and whatever `supervise`, `jobs`, `runner` and the two isolation leaves hold for the same reason.
- **Dependencies.** The rig leaf must follow every group the rigs reach (`supervise`, `jobs`, `runner`, `isolation`), so it runs after depth 2 and before the close.
- **Risk if not done.** About 30 or more internal items would stay `pub` with no clause, against I6.

## Change

1. **New leaf `rigs`** at a new depth 3 (`second/third/fourth/rigs.md`). The close moves to depth 4.
   - It rewrites the `tests/it` job rigs and `guard_cli_e2e`'s setup through operations and API items (route B). Where no driver crate is involved, it can instead move the guards into the lib with T4 includes (route A).
   - It then narrows every item held for the rigs.
   - Estimate: Sonnet, $9, cap $13.5, with one verifier.
2. **Gates swept in every open leaf and in the root README.**
   - A real-Docker guard may move into the lib under `<group>::…::tests::e2e`. It is run green, then red under its Bite, then green, under the lock.
   - The leaf writes the CI edits Eliott must make into its report. It never edits `.config/` or `.github/`.
   - Unused `pub` items are in scope.
   - Items that need the rigs are held for `rigs`.
3. **Close gates.**
   - The pre-condition checks the merge commits, not the deleted leaf branches.
   - The e2e gate runs the `it`-binary filter plus the lib `tests::e2e` modules.
   - The PR body carries the merged CI edit list, and notes under "not covered" that the Gates job's exact listing fails until Eliott applies it.
4. **Re-sizing.** `isolation_gateway` and `isolation_model_image` go from $9 to $6 each, measured on the pilot: $4.95 for 44 rows, with the rig items held. Projected total: about $105–110 against $82. That is about 1.3×, under the 1.5× line.
5. **Carry-overs folded into the leaf files.**
   - `jobs` re-checks `SweepError`, `ContainerGuard` and `HostPort`.
   - `evaluation_harness` routes `refuse_unanswered` and `settings_set_by`.
   - The isolation leaves re-check `HostPort`.

Approved by the coordinator. The rig leaf carries out Eliott's D2 ruling and adds no design decision.
