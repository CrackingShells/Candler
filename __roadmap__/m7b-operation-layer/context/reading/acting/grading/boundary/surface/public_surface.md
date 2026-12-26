# Public surface

**Goal**: What `candler-core` exposes is what a consumer needs, so a later change of a private step breaks no one
**Estimate**: Sonnet, $3 with its review, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../api_boundary.md` is `done`
- [x] `[nl]` The maintainer has seen the list of doubtful items
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` The workspace compiles with every target, and `cargo publish --workspace --dry-run` passes
- ✅ `[static]` Each item that stays `pub` meets a clause of §What a crate exposes; the report gives the clause of each item the operations made doubtful
- ✅ `[run]` An item made private can no longer be named from outside the crate; on the base it can
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: visibility only: no item moves and none is added. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: M7d and library users depend on this surface from the next release on; what they need is there, and the report names what to call
**References**: [Campaign](../../../../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §What a crate exposes](../../../../../../../../__design__/architecture.md) — clauses C1 to C4 and the worked examples; [CONTRIBUTING §Bumps](../../../../../../../../CONTRIBUTING.md) — a breaking `refactor`

## Step 1: Narrow the core
**Goal**: Items used only by the core are no longer `pub`.
**Implementation Logic**:
Start from the core items the binary imported at `934bc9c2` that nothing outside the core and the binary uses (`mint_job_id`, `reap_one`, `DockerDriver`, `orchestrate_with`, `ResolvedInputs` and their like). Judge each by the clauses, never by its number of callers. The body states the migration: call the operation. Doubtful items go to the maintainer before the commit.
**Deliverables**: `crates/candler-core/src/`
**Consistency Checks**: `! git grep -nE 'pub (async )?fn (mint_job_id|reap_one)' -- crates/candler-core/src && RUSTC_WRAPPER=sccache cargo check --workspace --all-targets` (expected: PASS)
**Commit**: `refactor(library)!: keep the steps of an operation private`
