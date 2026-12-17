# Interlude close (v0)

Leaf `rule_and_close`, run by the coordinator on `claude/test-suite-interlude-clean` at `f798a9f6`, against R04's baseline taken at origin/main `7d487453`. Not pushed.

**Verdict.** The test crates, the rule and the seams landed. The boundary map holds on every row. Every item test-only by construction has left the product crates: the two test features, the `testing` modules, the test overrides and the schema drift tooling. The 582 `pub` items whose only users outside their crate are tests are still public and listed (B7). That is the scope R04 sets for them: a count of callers cannot tell a test hook from API that only tests exercise yet, so campaign 2 classifies them by design.

## Leaves

| Leaf | Status | Merge | Note |
|---|---|---|---|
| test_std_and_core | done | f4fdf675 | candler-testkit renamed candler-test-std; core support moved to candler-test-core |
| test_driver | done | a1304e0d | the harness `conformance` feature became candler-test-driver |
| signal_decision | done | e35f1c9a | `Guard` and the marker sweep decide over read facts; six test overrides deleted |
| supervisor_seams | done | 8ec7a44f | five test-only seams deleted; guards drive real children |
| pub_inventory | done | 5299d73b | rustdoc-JSON and compiler inventory, read-only; design input for campaign 2 |
| narrow_core | done | d48c5e71 | `test-support`, core's self dev-dependency and the gated items gone; `supervise::signal` crate-internal |
| narrow_schemas_drivers | done | af72ac97 | schema drift check and pattern guard moved under `cfg(test)`; wire API kept |
| rule_and_close | done | this branch | AGENTS.md §Tests, Status, the map, the measure |

## Rulings

| Ruling | Reason |
|---|---|
| One shared `CARGO_TARGET_DIR` for the campaign, against `scripts/worktree.py`'s refusal, made safe by a locking wrapper that cleans the workspace members when the worktree changes | A separate target per agent once filled the disk; the wrapper serialises builds and keeps one copy of the dependencies |
| supervisor_seams F3: the reap→register refusal rows for the caller's own pid and pid 1 are dropped from the real-signal guard | Sending real signals there is unsafe; the refusal is guarded at unit level over facts |
| supervisor_seams F6: keep the allowlist where the public API allows it, else `over_docker`; never widen | No public constructor exists for an allowlisted `DockerDestroyer` |
| supervisor_seams F7: the probe branch is waived; the report describes the paused-clock variant | The paused clock fails for the spawn deadline, so the real-clock guard stays; `Supervisor::with_clock` is a future seam |
| Depth 2: a guard of a removed item moves into its module's `tests.rs` (route A) or goes through the public producer (route B) | In-crate tests cannot use candler-test-core or candler-test-driver: they link a second candler-core whose types do not unify |
| I.3 removes only items test-only by construction (gated on a test feature, an override a test swaps in, tooling only a test runs). A `pub` item that only tests call today is listed, not narrowed | The first run narrowed by usage: six statistics modules and five harness helpers, with about 480 core rows projected at ten times the leaf's cost. Usage cannot tell a test hook from API not yet consumed (`EffortLevel::from_text` is a parser of the harness's own setting text). That narrowing was dropped from history rather than reverted |
| candler-schemas: an item with no caller in this repository is not test-only | candler-schemas is the wire contract plugins pin, on its own release line; `from_text` and the builders were designed as that contract (M1). Every consumer goes through the API |

## Boundary map on the tip

Each row is run as R04 writes it. Every empty result was checked a second time with a query of another shape, listed in the last column.

| Row | Baseline (`7d487453`) | After (`f798a9f6`) | Expected | Result | Second shape |
|---|---|---|---|---|---|
| B1 no test feature in product crates | 28 units; 6 manifest lines | 0 hits over `crates`; manifests: no `[features]` table in any crate, the only `conformance` is candler-test-driver's description text | 0 in product crates | PASS | literal `cfg\(.*feature` over the product `src` set: 0 |
| B2 no test module in product crates | 3 | 0 | 0 | PASS | `mod (testing\|conformance)`, `testing::`, `conformance::` over product `src`: 0 |
| B3 no test-only override | (a) 11; (b) seams `with_verifier`, docker unit module | (a) 1: `deadline.rs`, the product clock R04 keeps; (b) 25 hits, all `#[cfg(test)]` modules, impl headers and refusal tables, no override | 0 or each with a reason; `deadline::Clock` stays | PASS | wider wording (`test[- ]only`, `only (for\|in) tests`, `for testing`, `test hook`, `testing purposes`) over product `src`: 0 |
| B4 test crates keep their layer | candler-testkit: no deps | candler-test-std: no Candler dependency; candler-test-driver: harness and schemas; candler-test-core: core, harness, schemas (core depends on both) | as listed | PASS | n/a (non-empty) |
| B5 no product `src` uses a test crate | 0 | 0 | 0 | PASS | `[dependencies]` of the six product manifests: no `candler-test-*` |
| B6 guards reach support through test crates | testkit 32/35; `candler_core::testing` 61/96; `isolation::testing` 13/14; `candler_harness::conformance` 3/4 (files/uses) | old paths 0/0 each; `candler_test_std` 34/37, `candler_test_driver` 3/4, `candler_test_core` 62/110 | old 0; new names carry the users | PASS | n/a (non-empty) |
| B7 no item test-only by construction is public; the items only tests use are listed | 586 compiler-classed test-only items (544 in the table, 42 named in docs); plus the feature-gated items the probe cannot see | gated items: none left (B1). Test tooling: the 4 schema drift items are no longer public. Listed, still public: core 517, schemas 49, harness 10, claude-code 5, opencode 1 | as stated | PASS | `pub` spot check of the statistics and harness rows the first run had narrowed: all public |
| B8 docs agree with code | AGENTS.md:79, 81, 84; core README:23; `platform_inventory.toml:32` (`kill_all`) | 0 hits over the docs set; `platform_inventory.toml` names neither `kill_all` nor `test-support` | only the new names | PASS | semantic "where test support lives": AGENTS.md §Tests; no old name |

B7's counts on the tip are derived, not re-measured with rustdoc JSON. The first run measured them on its tip: core 504 still public and 13 narrowed (all thirteen in the six statistics modules), schemas 49 and 4, harness 5 and 5, claude-code 5, opencode 1. The clean tip's crate code differs from that tip by exactly the dropped statistics and harness narrowing (`git diff --stat` over `crates`), so those 18 rows are public again. A `pub` grep over `analysis/` and `spec.rs` confirms each one.

## Double build

The number of distinct non-test `candler_core` lib artifacts:

| Build | `7d487453` | tip `f798a9f6` |
|---|---|---|
| `cargo build --workspace --tests` alone | 1 (features `[test-support]`) | 1 (features `[]`, hash `15242ea1`) |
| `build --workspace --tests` then `build --workspace` | 2 (features `[]` and `[test-support]`) | 2 (features `[]` both, hashes `15242ea1` and `3205da79`) |

The gate's measure, `build --tests` alone, is 1 both before and after. On main, the double build R04 named showed up only across the two invocations. The feature caused it there, and the feature is gone. The tip still builds core twice across the two invocations, for a second reason that the feature split used to hide. Under `--tests`, dev-dependencies turn on extra features of third-party crates that candler-core depends on: `once_cell` gains `std`, `getrandom` gains `std` and `sys_rng`, and `bit-set`/`bit-vec` gain `default`. Cargo's resolver 2 does not apply dev-dependency features to a build without dev targets, so core's dependency hash differs between the two invocations. Removing it would mean aligning those features in the workspace manifest. That is outside this PR's purpose and is listed below.

## Gates run on the tip

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: clean.
- `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets`: clean.
- **Full nextest run, once, on the tip:** 838 run, 838 passed, 31 skipped. Main had 864 tests with 31 ignored; the difference is guards moved, added or deleted by the leaves, each listed in its leaf report.

## Removed

- The leaf worktrees and branches of the first run, each removed after its merge, and the temporary leaf branches of the replay.
- The verifier scratch directories, and every agent's scratch subdirectory.
- The probe branches: none was left, because the supervisor_seams probe branch was waived (F7).
- The first run's shared target directory `candler-interlude-target` (5.5 GB), the inventory probe data (108 MB) and the B7 re-run data. The clean worktree's own target directory goes with the worktree.
- No Docker object made by the campaign is left. The `run_in` docker world removes its images on drop.
- Three orphaned trapping children that seams test runs leaked (pgids 59488, 63246, 63249) were killed during depth 1.

## Not verified

- The Linux `/proc` reader of the signal decision ran only through the Linux type check; this host is macOS. CI runs it.
- The panic path of the `run_in` docker world's `Drop` was not demonstrated. Doing so would have meant removing an image the campaign did not make.
- The moved trace guard (`controls/tests.rs`) is in no CI e2e filter. It was in none before the move either.
- B7's counts are derived from the first run's measure (above), not re-measured on this tip.

## Observations

- **History.** The first run narrowed by usage, and its tip `1a7d4ab4` on `claude/test-suite-interlude-2e9d08` holds that narrowing. This branch was cut again from `7d487453`: the design and plan were corrected at their source, the sound commits replayed unchanged, and the usage narrowing left out.
- **dirtree-rdm grammar gaps:** the commit type `reports(...)` fails `validate` on four leaves, and Progress rows need `task/` or `---` in the branch column, so the leaf branches go in Notes.
- **codes.toml is append-only, so stale rows stay:** `candler_harness::conformance::Failure` and `candler_schemas::generate::SchemaFileError` now name paths that no longer exist. A retire mechanism for `[internal]` rows would keep the file true.
- **R04's double-build wording:** R04 states the double build as one build per invocation. It appears only across two invocations, and on the tip it has a second cause (above).
- **The rust-conventions review was folded into the spec-verifier pass** and was not run as a separate review.
- **Future seam:** `Supervisor::with_clock` would let the spawn-deadline guard run on a paused clock.
- **Campaign 2's input:** `pub_inventory_v0.md` lists the items only tests use, with the visibility their crate-internal users allow. Per module, each is API (stays `pub`, documented) or internal (narrowed, its guard beside the code or on a public path). Guards that move into a crate cannot use candler-test-core fixtures, so they need the crate's own builders. `ProcFile`, `ProcStat` and `read_proc_checked` are now single-user (`guard_signal.rs`).
- **Workspace feature alignment** for `once_cell`, `getrandom`, `bit-set` and `bit-vec` would remove the remaining double build of candler-core.
