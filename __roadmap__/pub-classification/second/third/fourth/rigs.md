# Rigs: the tests/it job rigs and the items held for them

**Goal**: no candler-core item stays `pub` only because a `tests/it` rig or `candler`'s `guard_cli_e2e` builds the isolation, supervision, job or runner graph by hand. Each such guard reaches its property through an operation, or sits in the lib beside the code (critical: this narrows public API and edits real-Docker guards)
**Estimate**: Sonnet, $9, cap $13.5 (A1); after the map, A2 re-sizes the leaf to $30 over three agents in their own worktrees: A $12 (cap $18), B $8 (cap $12), C $10 (cap $15). At the cap, stop, commit what is green, and list the items left in the leaf report. Builds use this worktree's own `target/`, with `RUSTC_WRAPPER=sccache` per command; the coordinator removes the worktree and its `target/` at the merge.
**Branch**: `test/pub-class-rigs`, worktree from `test/pub-classification` after depth 2 is merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/pub-classification HEAD` succeeds
- [ ] Every leaf report `__reports__/test_suite_review/leaves/pub_class_*_v0.md` lists its "held: rigs" items with the rig each one needs
**Success Gates**:
- ⬜ Every item a leaf report lists as "held: rigs" (27 from `isolation_container`, `Pinned` and `PinStore::held` from `inputs`, and those of `supervise`, `jobs`, `runner`, `isolation_gateway` and `isolation_model_image`) has a row in `__reports__/test_suite_review/leaves/pub_class_rigs_v0.md`: item, the verdict its leaf adjudicated, the rig and guards that reached it, the route now taken, and the coordinator's adjudication of any change
- ⬜ Each such item that its leaf ruled internal is private on the tip; `cargo check --workspace --all-targets` passes
- ⬜ Each rig is rewritten through operations and API items (route B), or its guards moved into the lib by T4 includes (route A), driver-naming guards included (A2: a driver crate depends on candler-harness only, so core's lib tests may use it, as `tree/tests.rs` and `controls/tests.rs` already do); the report says which, per rig, and why
- ⬜ Every guard rewritten or moved keeps its `Guards:`, `Oracle:` and `Bite:` lines and was seen red once under its Bite; every real-Docker guard touched ran green on Docker under the campaign's Docker lock, and each moved one also red; the report names each with its wall time and gives the CI edits the moved ones need (A2: the coordinator makes them at the close). `git diff test/pub-classification -- .config/ .github/` is empty
- ⬜ `candler-core` is no dependency of `candler-harness`, `candler-harness-claude-code` or `candler-harness-opencode`, dev or normal (A2); the tests that used it (`collect_files` over a driver's specs) live in candler-core, and `collect_files` and `OutputDigest` are private
- ⬜ No rig helper is written twice: what two guards share lives in `src/test_support/` or `tests/it/support/`, once
- ⬜ The filter the report names (every guard built on a rewritten rig, `it` and lib, and `candler`'s `guard_cli_e2e`) passes on the tip; counts on the base and the tip, each difference named
- ⬜ `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass
**References**: [A1](../../../../../__reports__/test_suite_review/leaves/pub_class_amendment_a1_v0.md) — why this leaf exists; [pub_class_isolation_container_v0](../../../../../__reports__/test_suite_review/leaves/pub_class_isolation_container_v0.md) — the held list and the e2e moves the pilot made; [pub_class_inputs_v0](../../../../../__reports__/test_suite_review/leaves/pub_class_inputs_v0.md) — the `Pinned` sharing guard; R05 §Contracts — the criterion, routes and T1–T4; `crates/candler-core/src/test_support/mod.rs` — T4/T5 includes
**Reuses**: `src/test_support/` (Docker fakes, ids, process, container_stop, test_image, legacy), `tests/it/support/`, `candler-test-core`
**Removes**: the `pub` of each held internal item; rig code that the rewrite leaves without a user
**Verifier**: one `spec-verifier` (Sonnet) pass, $1.5, told to assume something is wrong. Attack targets: (a) a rewritten guard that no longer reaches the path its Bite names (a rig replaced by an operation can skip the step it guarded); (b) a real-Docker guard whose run now differs from what its name says; (c) a rig helper kept twice. Nothing wider.

Rigs: `crates/candler-core/tests/it/support/job_orchestrate.rs` (944 lines), `wiring.rs`, `harness_facts.rs`, the `run_plan`, `job_store` and `gateway` support, `controls_e2e_runs`, and the setup of `candler`'s `guard_cli_e2e` (`kill_e2e`). Guards known to build on them: `guard_container_e2e/{control_e2e,create_e2e,gateway_e2e,mcp_tools_e2e,preflight_e2e,supervision_gates_e2e}`, `guard_job_orchestrate`, `guard_wiring`, `guard_harness_facts`, `guard_reference_plan` (the shared-pin guard). A test file that uses a harness driver crate can move into the lib: the drivers depend on candler-harness only, so no second `candler_core` is linked (A2 corrects A1 here).

Rulings of A2 (Eliott, 2026-12-18): D-R2 is settled by the corrected fact: `guard_session` moves into the lib and `exec_run` and its family go private. D-R6: the shared-pin guard moves into the lib; `Pinned` and `PinStore::held` go private. D-R7: an independent start-time reader in `candler-test-std` replaces `process_start` as an oracle in every crate's tests; `process_start` goes private. D-R1: `Runtime` is opaque and every field is private; a `candler` guard that builds one goes through an operation, and a gap is a doubt. D-R4: `gateway_e2e` moves like the others.

Scope boundary: the rigs, the guards built on them, the held items and their README rows. Verdicts are not reopened here: an item's verdict is its leaf's, as adjudicated; a rewrite that shows a verdict was wrong is reported to the coordinator, not acted on. `.config/`, `.github/` and `__reports__/test_suite_review/03-*` are out of scope.

## Step 1: Map the rigs (joint 1)
**Goal**: The coordinator holds the list of held items, the rig each needs, and a route per rig before any code changes.
**Implementation Logic**:
Collect every "held: rigs" item from the leaf reports. For each rig, list the internal items it builds and the guards built on it. Choose route B where an operation (run a job, `Isolation::{create,start,stop}`, the CLI for `guard_cli_e2e`) reaches the property the guard names, else route A by T4 include where no driver crate is involved; a guard with neither is a doubt. Name the filter and its base counts. Send the map to the coordinator with `SendMessage` and stop until it answers.
**Deliverables**: `__reports__/test_suite_review/leaves/pub_class_rigs_v0.md`, first section: the held items, the rig map with routes, doubts, the filter and its base counts
**Consistency Checks**: every held item of every leaf report appears in the map (expected: PASS)
**Commit**: `reports(test-suite): map the job rigs and the items held for them`

## Step 2: Rewrite the rigs and narrow (joint 2)
**Goal**: The held items are private and every guard that used them still bites.
**Implementation Logic**:
Apply the adjudicated map. Rewrite one rig at a time and commit it green before the next. Move route A guards with `git mv` or by line range, never retyped. Real-Docker guards that move go under `<module>::tests::e2e`, stay `#[ignore]`, and run green, red under the Bite, green under the Docker lock. Narrow each held item once nothing outside its module names it; the narrowing commit carries a `BREAKING CHANGE:` footer. Finish the report: rows, routes, red runs, Docker runs, the CI edit list, counts base and tip, deviations.
**Deliverables**: the rewritten rigs and guards; the moved guards' lib `tests` files; the narrowed items; `__reports__/test_suite_review/leaves/pub_class_rigs_v0.md`
**Consistency Checks**: the leaf's filter from the report, `RUSTC_WRAPPER=sccache cargo nextest run --workspace -E '<filter>'` (expected: PASS); `cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `refactor(test-suite): keep only the API of rigs public`
