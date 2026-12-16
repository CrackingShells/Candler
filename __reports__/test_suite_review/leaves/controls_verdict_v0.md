# Leaf report: controls verdict (v0)

Leaf `controls_verdict`, branch `fix/controls-verdict`, cut from origin/main c69fff62.

## Step 1: the defect on the base

`working(control)` of `guard_controls` now builds its measures from a sealed-manifest shape with
the two clock origins of `drive`: `session.yielded_at_ms` counts from preparation, so it carries a
container creation of 4 000 ms; `run.duration_ms` counts from the attempt, after the container
exists, so it does not. The harness exits 300 ms after end of input. Every working row of the
table is therefore a correct run under a creation longer than the exit latency.

Base outcome (`cargo nextest run -p candler-core --test it -E 'test(/^guard_controls::/)'`,
1 passed, 3 failed):

```
a working harness: got Err(Controls { harness: "claude-code 2.1.0", control: "c1",
reason: "c1 closed 0 ms after its last turn, not within 3000 to 4000 ms" }), expected a refusal of None
```

The same refusal fails `controls_record_is_reused_until_the_control_changes` and
`controls_never_model_reaches_the_verdict`, which need a passing verdict.

## Step 2: the verdict on events

Commit `b27a10db`. `verdict` keeps the event checks; `CLOSE_TOLERANCE_MS`, `C1_JOB_MS`,
`least_yield_ms`, `Measures.yielded_at_ms`, `Measures.duration_ms` and their keys in
`control_digest` are gone (colgrep finds none of the names under `crates/`). The two window rows
are deleted. `working()` keeps a manifest with both clocks, so the regression stays guarded:
the working row has a 4 000 ms container creation against a 300 ms exit, and passes on the tip.
`session.yielded_at_ms` is untouched in `runner/evidence/session.rs`: still recorded.

Tip outcome: `guard_controls::*` and `guard_session::session_close_follows_the_turns`, 5 passed.
`cargo fmt --check`, `cargo clippy -p candler-core --all-targets -- -D warnings` and
`cargo check --workspace --all-targets` pass. No reader of the removed fields outside the leaf's
files; the compiler named none.

Mutation: `verdict` stops checking `close_forced`.

```
c2 ignores end of input: got Ok(()), expected a refusal of Some("c2")
1 test run: 0 passed, 1 failed
```

Restored afterwards. After the review, each fault row differs from a working control in one
field, and two more mutations go red alone:

```
verdict stops checking end == closed:  c2 ends at the turn cap: got Ok(()), expected a refusal of Some("c2")
verdict stops checking nothing_pending: c1 ends with work pending: got Ok(()), expected a refusal of Some("c1")
```

Both restored. `__design__/architecture.md` §Session runner now lists the event checks and
says the harness leaves on end of input without being forced; "between `idle_s` and
`idle_s + 1 s`" and "C1 still waiting when its job ends" are gone (C1 waits when its second turn,
the woken one, is recorded and nothing is pending).

## Step 3: the real harness

Docker answered. `controls_e2e_pinned_harness_passes`, alone, with `--run-ignored only`:

```
PASS [  34.109s] guard_container_e2e::controls_e2e_runs::controls_e2e_pinned_harness_passes
Summary: 1 test run: 1 passed, 392 skipped
```

`docker ps -a` and `docker images` are the same before and after (only the listing order
changed): the run left nothing of mine to remove.
