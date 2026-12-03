# Treatment record guards: architecture of the rows (v0)

Date: 2026-12-03

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
decision-required: where G6 lives (one question, below)
---

## Purpose

Fix, before any test is written, what each guard row runs, what it asserts, what mutation turns it red, and which helpers it shares. Base: `df2fbd27` code. Every e2e row runs `candler run` on the fake-docker `World`, then `candler analyze` and `candler analyze --experiment <file>`.

## Shape of an e2e row

```
world() -> edit experiment.toml (factor block, replicates, [treatment] kept or dropped)
        -> launch_with(--set model.endpoint=<stub>)            [World]
        -> wait_for(sealed_runs() >= n)                        [World]
        -> grade_valid: manifest.integrity = {"kind":"valid"} + one E1 outcome per run
        -> observe(["analyze"]) and observe(["analyze","--experiment",file])
        -> assert: one comparison of the declared path, levels as the file writes them,
                   pairs_not_one_factor == 0
```

## Rows

| Row | Experiment it writes (main syntax) | Verbs | Oracle | Bite | Red on base for |
|:--|:--|:--|:--|:--|:--|
| G1 | factor `request.treatment`, two table levels `{name,tag=v1\|v2,source}`; `[treatment]` dropped; `tag_new_commit("v2")`; 2 reps | run, analyze, analyze --experiment | the file: 1 pair, 2 levels | CLI cross-check reads factors with `varying_paths` (leaf paths) | `experiment_disagrees` |
| G2 | factor `model`, levels `{id=a,effort=low}`, `{id=b,effort=high}`; 2 reps | run, analyze, analyze --experiment | the file: 1 pair, levels as tables | prefix refusal kept, or level read at the exact path | `factor_broader_than_variation` |
| G3 | factor `prompt.values.a`, levels `x`,`y`; 2 reps | run, analyze, analyze --experiment | the file: 1 pair, factor `prompt.values.a` | factor taken as the folded root `prompt.values` | plain: `pairs_not_one_factor=1`, 0 comparisons; `--experiment`: `experiment_disagrees` |
| G4 | `[fixed] model.effort`, factor `model` with levels `{id=a}`,`{id=b}`; 2 reps | run, analyze, analyze --experiment | the file: a fixed leaf beside a factor's key is held, not owned: accepted, 1 pair on `model` | factor owns the whole subtree, or any fixed leaf under the factor path is refused | a refusal (stage to be recorded in step 2) |
| G5 | factors `model` `{id=a},{id=b}` and `model.endpoint` two URLs; 1 rep, 4 cells | run, analyze, analyze --experiment | the file: 2 comparisons, one per factor, each blocked by the other | a factor that prefixes another disables blocking | `not_one_factor` |
| G7 | factor `instructions.global`, two inline texts; `[treatment]` dropped (no skill); 2 reps | run, analyze, analyze --experiment | the file: 1 pair, 2 texts | treatment required at parse | `MissingField{treatment}` |
| C1 | as G7 but `[treatment]` kept (the world's `demo@v1`) | same | the file: 1 pair | n/a (control) | green |
| C2 | the world's `model.id` factor with two levels; 2 reps | same | the file: 1 pair | n/a (control) | green |
| G6 + twin | held `{a:1,b:2}` vs `{a:2,b:3}`, only `a` declared (refused); twin `{a:1,b:2}` vs `{a:2,b:2}` (accepted) | `class_verdict` | hand verdict from I7 | "accept any leaf below a declared path" turns the refusal red | refusal green; twin red |

C1 against G7 isolates one variable (the `[treatment]` table). C2 against G2 and G3 isolates the shape of the level.

## Reused and shared

| Need | Reused from | Shared helper |
|:--|:--|:--|
| experiment, skills repo, fake docker | `world()`, `World.experiment` | none |
| second commit/tag for G1 | `World::tag_new_commit` | none |
| launch, wait, store | `launch_with`, `wait_for`, `sealed_runs`, `assert_sealed`, `calls` | none |
| `analyze` process, outcome records | `analyze`, `record`, `request`, `EVALUATOR`, `OutcomeWriter` (already in `guard_analyze.rs`) | none |
| edit the experiment file | `fs::read_to_string` and `replace` on `World.experiment`, as `World::set_source_line` does | none |
| **run, wait, integrity valid + E1 outcomes** | not in `World` | **`ran(edit) -> World`** (uses `grade_valid`) |
| report or refusal code of one verb | not in `World` | **`observe(world, args) -> Result<Value, String>`**, with one `problems(row)` assertion |

`ran`, `observe` and the assertion are used by all eight e2e rows and exist nowhere in `World`; the reference branch writes them inline in one loop, which would hide which row is red, so here each row is its own `#[test]` over them. The shape follows `f1_a_declared_factor_is_analysed_by_its_levels` on `analysis-factors/one-factor-concept`.

## Why no row duplicates a guard

| Existing rows in `guard_analyze.rs` | Why it does not cover the new rows |
|:--|:--|
| `a1_*`, `c6_*`, `a3_*`, `r2_*` | hand-seeded manifests (`seed`, `layout`), one scalar factor `plan.model`; no `candler run`, no table levels |
| `a2_a_wrong_experiment_is_refused_through_the_binary`, `two_by_two` | scalar factors in hand-seeded manifests: it covers the cross-check and the prefix refusal on scalars, not a factor whose level is a table, a treatment, or a path below a held table |
| none | no existing row has a store made by `candler run`, a skill tag factor, `instructions.global`, fixed-beside-factor, or a treatment-less file |
| `guard_comparability.rs::class_verdict_table` | 92 data rows, none with an object-valued held path (checked), so neither G6 nor its twin is there |

## Findings against the leaf spec and open questions

| # | Item | Proposal |
|:--|:--|:--|
| Q1 | `compare.rs` has no `#[cfg(test)]` module and no test constructs an `ArmView` there; the existing verdict tests are in `crates/candler-core/tests/it/guard_comparability.rs`, which builds arms from literals through `read_arm`/`manifest_doc`. A `compare.rs` module would copy that builder | write G6 and its twin in `guard_comparability.rs` beside `class_verdict_table`, reusing `read_arm` (one file outside the two named); or confirm the copy |
| Q2 | `--set model.endpoint=<stub>` is a no-op for `run` (the world's file already fixes it; the probe says only `resolve` needs an answer) | pass it as the spec says unless you prefer it dropped |
| Q3 | G4's oracle (a fixed leaf beside a factor key is accepted) rests on the plan's table, not on code I have read; step 2 records the actual refusal stage | agree that G4 asserts acceptance with one comparison on `model` |

## Coordinator's go
Go for steps 2 and 3. Q1: G6 and its twin go in `crates/candler-core/tests/it/guard_comparability.rs`, built through `read_arm`/`manifest_doc`. Q2: no `--set` that does nothing. Q3: G4 asserts acceptance with one comparison on `model`; its footprint is `{model.id}`.
