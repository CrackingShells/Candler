# Foundation: criterion and test-support module

**Goal**: an agent classifying a `pub` item finds the API-or-internal criterion written in the design, and a guard that moves beside its code finds shared test support in the crate instead of bringing its own copy (critical: every later leaf rests on both)
**Estimate**: Sonnet, $6, cap $9. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the shared target dir the campaign README names; the close leaf removes it.
**Branch**: `test/pub-class-foundation`, worktree from `test/pub-classification`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/pub-classification HEAD` succeeds
- [ ] `[cmd]` `docker info` succeeds (the trace-context guard runs on Docker)
**Success Gates**:
- ⬜ `__design__/architecture.md` §Workspace has a subsection "What a crate exposes" holding the criterion of R05 §Contracts (C1–C4, the internal definition, I1–I6) with three worked examples: `EffortLevel::from_text` is API (C4), `holm_groups` is internal, `EndInput` is internal through route A. On the base the design has no such text.
- ⬜ `AGENTS.md` §Tests's sentence "Whether a `pub` item is API is a design decision about its consumers…" links to that subsection
- ⬜ `crates/candler-core/src/test_support/` exists, reached by `#[cfg(test)] mod test_support;` in `lib.rs`; its items are `pub(crate)`; `cargo build -p candler-core --release` compiles none of it (no `test_support` symbol in a non-test build)
- ⬜ `jobs/orchestrate/controls/tests.rs` holds no helper that `test_support` or `tests/it/support/` also defines (`docker`, `image_id`, `random_job`, the silent `EventSink`, the image-cleanup `World` parts that are generic); the guard's own `World` setup and `check` stay with it
- ⬜ The T4 probe has a recorded result: either one support source compiles in-crate, from `tests/it/support/` and from `candler-test-core` (and those copies are gone), or the module stays in-crate only and each remaining duplicate is named in the report
- ⬜ The trace-context guard ran on Docker with `--run-ignored only -j1`: green, red under one mutation of `isolation::gateway::census_context`, green again; the Docker image set before and after is identical
- ⬜ `cargo check --workspace --all-targets` and the Linux-target check pass; `cargo nextest run -p candler-core --lib -E 'test(/controls::tests/)'` passes
**References**: [R05 §Contracts & Invariants; §Verified facts G4–G6, G10](../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md) — the criterion text, the test-support contract and the probe; [AGENTS.md §Tests](../../AGENTS.md) — the cycle rule; `crates/candler-core/tests/it/support/test_image.rs` — the by-path idiom
**Reuses**: `tests/it/support/{gateway.rs,test_image.rs}` (the helpers the controls world duplicates), `candler-test-std`
**Removes**: the duplicated helpers of `controls/tests.rs`
**Verifier**: none; merges on the leaf report plus the Docker run evidence (the commands and their output tails pasted in the report).

Scope boundary: the criterion text, the test-support module and the controls test world. No `pub` item is narrowed here; no file under `.config/` is edited (the trace guard's CI filter is Eliott's decision, R05 surfaced decision 1).

## Step 1: Write the criterion
**Goal**: The criterion lives in the design and AGENTS.md points to it.
**Implementation Logic**:
Add a subsection "What a crate exposes" under `### Workspace` in `__design__/architecture.md`, after the crate table. Take the wording from R05 §Contracts (the clause table C1–C4, the internal definition, invariants I1–I6) and add the three worked examples, each in one or two sentences saying which clause decides it and why a caller count would have decided it wrongly. Keep it short: the design states the rule, R05 keeps the reasoning. In `AGENTS.md` §Tests, turn the existing sentence on design decisions into a link to the subsection; add nothing else there.
**Deliverables**: `__design__/architecture.md` (subsection "What a crate exposes"); `AGENTS.md` (one link)
**Consistency Checks**: `grep -n 'What a crate exposes' __design__/architecture.md AGENTS.md` prints one heading and one link (expected: PASS)
**Commit**: `docs(test-suite): state when a pub item is API`

## Step 2: Create the test-support module and probe the single source
**Goal**: Shared test support for candler-core's own unit tests exists, compiled only for tests, in one source where the probe allows.
**Implementation Logic**:
Add `#[cfg(test)] mod test_support;` to `crates/candler-core/src/lib.rs` and create `src/test_support/mod.rs` with a module doc that states T1–T4. Probe first, on one small file (the Docker command runner): add `#[cfg(test)] extern crate self as candler_core;` at the crate root, write the file against `candler_core::` paths, and include it by `#[path]` from `src/test_support/`, from `tests/it/support/` and, if a `candler-test-core` copy exists, from there. Record in the report whether each of the three compiles. If all compile, move the shared helpers into that source and delete their copies; the binary's test crate keeps including `test_image.rs` by path. If any fails, keep `test_support` in-crate only, drop the `extern crate self` line, and name each duplicate that remains. Do not invent a third scheme. Only helpers at least two guards need go in (T2).
**Deliverables**: `crates/candler-core/src/lib.rs` (`test_support` line, and the `extern crate self` line if the probe holds); `crates/candler-core/src/test_support/mod.rs` and the helper files (`docker`, `random_job`, `image_id`, `Silent`, and the generic image-cleanup guard); the include lines in `crates/candler-core/tests/it/support/{mod.rs,gateway.rs,test_image.rs}` if the probe holds
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS); `cargo nextest run -p candler-core -E 'binary(it) & test(/guard_gateway|guard_container/)' --no-run` builds (expected: PASS)
**Commit**: `test(test-suite): add the crate-internal test-support module`

## Step 3: Fold the controls test world onto it
**Goal**: The trace-context guard uses `test_support`, and still bites.
**Implementation Logic**:
Replace the helpers in `src/jobs/orchestrate/controls/tests.rs` that `test_support` now provides; keep the guard's specific setup (`World::new` wiring, `DockerControlRunner::run_in`, `stored_trace`, `check`). Run the lib filter, then the Docker guard with `--run-ignored only -j1`. Record `docker image ls -q | sort` before and after the run. Mutate `isolation::gateway::census_context` (`src/isolation/gateway.rs`) so the first event is not the first request with tools, see the guard fail, revert, see it pass. Paste the three outcomes in the report. Write `__reports__/test_suite_review/leaves/pub_class_foundation_v0.md`: the criterion's location, the probe result, the helpers moved and removed, the duplicates left (if any), the red run, the image diff, and the spend so far.
**Deliverables**: `crates/candler-core/src/jobs/orchestrate/controls/tests.rs`; `__reports__/test_suite_review/leaves/pub_class_foundation_v0.md`
**Consistency Checks**: `cargo nextest run -p candler-core --lib -E 'test(/controls::tests/)'` (expected: PASS); `cargo nextest run -p candler-core --lib --run-ignored only -j1 -E 'test(/trace_context_first_event/)'` lists the guard as passed, not skipped (expected: PASS)
**Commit**: `test(test-suite): fold the controls Docker world onto test support`
