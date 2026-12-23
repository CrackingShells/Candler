# Candler: rules for agents

Candler is a Rust workspace (`crates/`). These rules apply to every `.rs` file and every
document an agent writes here. Humans follow them too.

## What sane work means in Candler

The README promises provenance, per-run tool census, and grading of artifacts "already on
disk". Those promises hold only if each kind of state Candler stores (a sealed run, its outputs, an
outcome, a tool census) has one producer, and that producer is Candler's own code. A test that
needs such a state asks Candler to make it, under a scripted agent if it must; it does not assemble
the state by hand, because a second producer can only agree with the first by luck. Where Candler
leans on something it does not own (a container daemon, a harness binary, a model), a stand-in is
fine for as long as a test that runs in CI holds it to the real thing. The README also promises
"thin surfaces over that API", so each input a consumer writes has one reader, below every surface,
and that reader refuses what it does not understand: a second, more lenient reading of the same
declaration is a defect even when nothing reaches it yet. A change is done when a consumer's path
through it has been seen working, and seen failing without it; how many tests or lines it moved says
nothing either way.

## Rust: Grit

The Rust conventions are [Grit](https://github.com/PCfVW/Amphigraphic-Strict/tree/master/Grit).
When writing Rust, follow Grit (strict Rust) rules:

1. ADD explicit lifetimes to all public function signatures
2. USE explicit conversions (.as_str(), .as_bytes(), .to_owned()) instead of relying on Deref
3. NEVER use .unwrap() or .expect() in library code - propagate errors with ?
4. NEVER use Box<dyn Any> - use generics or concrete types
5. ISOLATE unsafe code in dedicated modules with SAFETY comments
6. USE owned types (String, Vec<T>) in async function signatures, not references
7. MATCH all enum variants explicitly - never use _ catch-all without documenting why
8. USE thiserror for library error types, anyhow for applications
9. PREFER iterator chains (.iter().map().collect()) over imperative loops for transformations
10. STANDARDIZE on tokio for async runtime - never mix runtimes
11. ADD #[non_exhaustive] to public enums that may gain variants
12. ADD #[must_use] to public functions that return a value with no side effects

Before writing or editing any `.rs` file, load the `rust-conventions` skill
(`rust-conventions:rust-conventions`) and follow its trigger checklist: doc comments, `# Errors`
sections, `#[must_use]`, `#[non_exhaustive]`, and the `// CAST:`, `// INDEX:` and `// BORROW:`
annotations. After writing Rust, have the `rust-conventions:rust-conventions-reviewer` agent
review it.

The workspace lints in the root `Cargo.toml` (`[workspace.lints]`, inherited by every crate with
`[lints] workspace = true`) are the enforced subset of these rules. Passing them is necessary, not
sufficient: the rules above and the skill's checklist still apply where no lint reaches.

Rule 1 holds without exception: public functions that return a borrow name their lifetime
(`fn name<'a>(&'a self) -> &'a str`). `clippy::needless_lifetimes` is allowed workspace-wide for
that reason, so do not elide them.

A local lint suppression is `#[expect(<lint>, reason = "…")]`, so it fails once the lint stops
firing. `#[allow]` is denied in `src/`. In `tests/` it is allowed, with a reason, only where an
`expect` cannot hold, such as a support module shared by several test binaries. Grit's markers
(`EXHAUSTIVE:`, `WIRE:`, `CAST:`) open the reason or stay beside it.

A crate's modules are its namespace: a crate root declares its modules and does not re-export their
items, and callers write `candler_schemas::primitives::Digest`.

## Source files say what is

Comments, doc comments, `#[deprecated(note)]` and schema `$comment`s describe the code as it is.
They carry no history, origin, "legacy" or "previously", no roadmap or plan references, and no
other meta-discourse; the code reads as if it had always been intended that way. The reasons
behind a decision go to `__design__/` or `__reports__/`.

## Tests

How to judge, write and run a test is the `designing-tests` skill's; these are the rules this
repository adds and where each is held.

- A test is a guard: its doc comment carries `Guards:`, `Oracle:` and `Bite:` lines, and it was seen
  red under its Bite before it passed. A confirm goes once its guard passes; a probe's answer goes in
  a report, not in a test.
- No test asserts on elapsed time or sleeps to synchronise. A guard asserts an event or an ordering,
  or drives an injected clock (`CloseRule`, `Scheduler::with_clock`). A fake that must outlive an
  action waits on a release the test writes (`Until::Release`, `Rig::release`), and a stop under
  test runs on a short grace (`Graced::with_grace`). A hang deadline (`candler_test_std::wait::until`
  with `HANG`, never under 30 s) and the product's own bounded waits are not oracles.
- Stored state comes from Candler's producers: `candler_test_core::fixtures` builds it over
  `RunManifest::builder` and the steps of `RunWriter` (see [What sane work means](#what-sane-work-means-in-candler)).
- Test support lives in three test crates, each named for the layer it may reach:
  `candler-test-std` reaches nothing in Candler (the oracle side: leak scans, waits);
  `candler-test-driver` reaches candler-harness and candler-schemas (the shared driver suite);
  `candler-test-core` reaches candler-core and below (fixtures and fakes over candler-core). They
  serve the integration tests under `tests/`. Search them and the crate's own `tests/it/support/`
  before writing a helper. A helper that exists twice is a defect.
- Unit tests of a crate's private code live in its own `#[cfg(test)]` modules, as in any Rust crate.
  They may use `candler-test-std`, never `candler-test-core` or `candler-test-driver`: those depend
  on the crate under test, so Cargo links a second copy whose types do not unify with the crate's own.
- Nothing compiled outside `cfg(test)` exists for tests: no test feature, no item gated on one, no
  override a test swaps in, no test tooling.
  [Whether a `pub` item is API](__design__/architecture.md#what-a-crate-exposes) is a design
  decision about its consumers, never a count of who calls it today; a test under `tests/` uses
  the API as a consumer would.
- The guards of a private decision live beside it in a sibling `tests.rs`, reached by one
  `#[cfg(test)] mod tests;` line. A seam a test needs is built as a pure decision over facts
  (`CloseRule`, the signal guard) or an injected clock (`deadline::Clock`,
  `Scheduler::with_clock`), never as a public override a test swaps in.
- A re-exec entry (a `#[test]` that a guard starts as its child process) is not a test, and its doc
  comment says so.
- Run the tests that own the code you touch, by their nextest filter, and `cargo check --workspace
  --all-targets` after a public-type change. CI runs the whole suite on every pull request.

## Checks

These are the gates CI runs on every pull request. While working, run the tests [§Tests](#tests)
names, not the whole suite.

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

CI also builds each published crate from its tarball and runs a job with the binary installed from
them: `cargo publish --workspace --dry-run`, `python3 scripts/install_packaged.py --root DIR`, then,
with Docker, `python3 scripts/smoke_installed.py --candler DIR/bin/candler --fakemodel
DIR/packages/candler-core-*/assets/docker/fakemodel`.

The JSON Schema files under `crates/candler-schemas/schema/` are generated from the wire structs
and committed. A struct or doc-comment edit that changes them fails the drift test until the
files are regenerated with `CANDLER_BLESS_SCHEMAS=1 cargo nextest run -p candler-schemas drift`.

## Where things are written down

- [CONTRIBUTING.md](CONTRIBUTING.md): commit messages, types and scopes, versioning, branches
  and integration.
- [__design__/architecture.md](__design__/architecture.md): the architecture, the crate layout
  (§Workspace) and the wire encodings (§Wire encodings).
- [__roadmap__/leaf_template.md](__roadmap__/leaf_template.md): the shape of a roadmap leaf and the
  conventions behind it.
