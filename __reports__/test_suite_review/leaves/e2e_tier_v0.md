# Leaf report: e2e tier (v0)

Leaf `e2e_tier`, branch `test/test-suite-e2e`, cut from `test/test-suite`. Three commits: the i8
release gate, the real-only merges, the groups and the generated list.

## Step 1: the i8 release gate

The fake model no longer holds its answer for 100 s: `fakemodel.py` polls `FAKE_DIR/release`
(`wait_for_file`, the helper `exit_on_done_file` now uses too), and `i8_e2e.rs` writes the file
after its "end" seek. The elapsed assertion, the wall-time print and the `.*i8_` nextest override
are gone. i8 passes in 22 to 40 s instead of 107 to 112 s. Seen red under three Bites, each
reverted: the evaluator audience also resolved for the agent (canary name in the agent's inspect),
the canary pushed into the container env, a ground-truth step skipped with the canary written
into the servers tree (the start seeker found `/work/srv/leak.txt`).

## Step 2: merges and label scope

| Merged guard | Where its facts live now | Seen red under |
|---|---|---|
| `b12_sweep_scope` | `destroy_verifies_by_one_inspect` (sibling job without proof survives; lost job's container and network go; current job's unrecorded containers refused; run sweep destroys by id) | `inspect_many` failing the whole call; sweeper listing by `candler.test`; lost job's network left |
| `parity_one_installed_server_one_traced_call` | `graded_run_sees_trace`: the model receives the tool's text, `mcp.servers.parity.command` is resolved, the rendered file holds the resolved command, on both harnesses. The one-origin row is the plug-in fixture's own `origins.count == 1` | the Claude Code driver rendering no `args` (rendered-file row and the stamp row go red) |
| `opencode_probe_reads_each_real_base_image_version` | the OpenCode row of `control_each_kind_runs_on_the_real_base`, against `<binary> --version` and the image label | probe without HOME and state (`makeDirectory` exit 1) |
| `egress_proxy_never_resolves_a_listed_host_to_itself` | row 13 of `egress_allowlist_holds_on_a_real_daemon`, with `silent.test:7005` listed | a network alias per listed host on the proxy |

`b08_self_expiry` asserts exit 124 only (red without the `timeout` wrapper, after the supervisor's
60 s deadline). `i8` and the graded guard no longer compare a global `docker ps -aq`: i8 looks for
leftovers by the job label, the fake's id and the job's networks, seen red with the cleanup
removed before the check.

## Step 3: groups, list, cache

`.config/nextest.toml` has two groups. nextest applies the first override that matches, so the
narrow one comes first: `container-e2e-parallel` (3 threads) holds `b08` and `b09`;
`container-e2e-serial` (1 thread, hang ceiling 60 s x 12 = 720 s, the old i8 ceiling, so a cold runner can build the harness images in whichever real-harness guard runs first) holds every other e2e guard, the four real-harness
guards among them.

Finding: a first try with 3 threads for every non-harness guard (the harness override was
shadowed by the first match, so in fact for all) ran in 124 s and failed two guards. Two guards
raced on the `candler-test-testagent` image (one builds and removes it, the other has found it),
and `create_attach` and `server_that_exits_refuses_the_job_in_docker` share the label
`candler.test=create_attach`, so one probe count saw the other's containers. The env-image and
MCP-tool guards also list the images present before and after their own build, so a concurrent
build is adopted and removed. Only guards that run a pulled public image under their own label are
safe in parallel today. Letting more guards run together needs the found-or-built images removed
by no guard (or prebuilt by the job) and unique labels: a follow-up, not this leaf.

`.config/e2e-guards.txt` is the Linux listing: 25 guards, `b09_host_uid_sealable` included (it
exists on Linux only; a Mac lists 24). The header holds the command and the one `# filter:` line both workflows read, so a filter edited in one place only fails Gates. The header says the `b09` line is Linux-only and is kept when regenerating on a Mac. The Gates step
`Check the real-Docker guard list` runs `{ grep '^#' list; <command>; } | diff - list`.
`container-e2e.yml` loses the PASS-grep step and its hand list, gains the rust cache the way Gates
has it (`save-if` on `main`), and keeps `--no-tests=fail`.

Gates on a renamed guard (scratch commit, dropped): with `b06_kernel_facts` renamed the step
prints

```
14c14
< candler-core::it guard_container_e2e::container_run_e2e::b06_kernel_facts_renamed
---
> candler-core::it guard_container_e2e::container_run_e2e::b06_kernel_facts
::error::the real-Docker guards differ from .config/e2e-guards.txt: regenerate it as its header says
```

and exits 1 (on this Mac it also shows the `b09` line, a Linux-only guard).

## Full e2e run

`cargo nextest run -p candler-core -p candler --test it --run-ignored only --no-tests=fail
--no-fail-fast -E 'test(/^guard_container_e2e::/) | test(/^guard_cli_e2e::/)'`, local Docker, Mac:
24 tests, 24 passed, 285 s against the 465 s baseline.
Docker before and after: containers, networks except the bridge id the listing orders
differently, and volumes are as before; the two images the guards built (`candler-test-gateway`,
`candler-test-testagent`) and the lost-job network a Bite run left were removed by exact id.
