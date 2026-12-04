# Dogfood log: Candler in the colgrep markdown-sections study

This is a running log of frictions with Candler (main df2fbd27), appended by every leaf. It is
append-only: an entry is corrected by a later entry, never edited. The dogfooding report at close
is written from it.

**Entry format:**
- **id** and **date**, then the **leaf**.
- **What was tried**, then **what happened**, with the path and line or the refusal code.
- **Kind:** `gap`, `bug`, `doc`, `friction` or `works`.
- **Severity** for this study: `blocks`, `costs` or `none`.
- **Workaround used,** if any.

---

## D1 (2026-12-03, coordinator, survey)
- **Tried:** giving an evaluator a file of per-event rows as evidence.
- **Happened:** evidence is `{ref?, note?}` only. A `path:` ref is run-relative, so an evaluator
  cannot attach a file it wrote, and scratch is removed after each request
  (`docs/contract/evaluator-protocol.md`).
- **Kind:** gap. **Severity:** costs.
- **Workaround:** one evidence entry per read event, with an `event:` ref and a JSON note
  (architecture S2).

## D2 (2026-12-03, coordinator, survey)
- **Tried:** testing count outcomes with `analyze`.
- **Happened:** `analyze` uses only status and weight and ignores `value`. `--table runs` has no
  per-outcome values (`docs/statistics.md`; `commands/analyze.rs`).
- **Kind:** gap. **Severity:** costs.
- **Workaround:** the battery reads `candler show` JSON (probe P4). The count-as-weight encoding
  is probe P3.

## D3 (2026-12-03, coordinator, survey)
- **Tried:** reading what an agent's tool call returned.
- **Happened:** the trace's `tool_result` holds only `is_error`, `denied`, `exit` and `raw_ref`.
  The text is only in the gzip stream (`docs/contract/trace-file.md`).
- **Kind:** friction. **Severity:** none if `raw_ref` resolves (probe P5).

## D4 (2026-12-03, coordinator, survey)
- **Tried:** keeping a secret away from evaluators.
- **Happened:** the evaluator process inherits the whole `candler evaluate` environment, with no
  allowlist (`crates/candler-core/src/evaluation/engine/mod.rs:531-552`). Any key exported in that
  shell reaches every plug-in.
- **Kind:** gap (security). **Severity:** costs.
- **Workaround:** export the RiVault key only in the evaluate shell.

## D5 (2026-12-03, coordinator, survey)
- **Tried:** reading the diet kit for the treatment factor.
- **Happened:** a comment there says `request.treatment` is refused as a factor, but
  `preflight.rs:143-160`, `plan.rs:544` and `execution.rs:1308-1330` admit it. The level syntax in
  TOML is not documented in `docs/contract/experiment-file.md`.
- **Kind:** doc. **Severity:** costs (probe P1).

## D6 (2026-12-03, coordinator, survey)
- **Tried:** reading `docs/statistics.md` for a paired or blocked count test.
- **Happened:** "The runs are not paired, so a paired test does not apply." There is no clustering
  by a block factor and no non-inferiority test.
- **Kind:** gap. **Severity:** costs.
- **Workaround:** the study battery.

## D7 (2026-12-03, coordinator, roadmap)
- **Tried:** committing study files under a study's own scope.
- **Happened:** the `commit-msg` hook and `cog verify` refuse any scope outside `cog.toml`. A study that uses Candler has no scope of its own, and adding one changes `cog.toml` on main (`CONTRIBUTING.md` §Scopes, §Enforcement).
- **Kind:** friction. **Severity:** none.
- **Workaround:** scope `evaluation`, the area the study's plug-ins exercise.

## D8 (2026-12-03, coordinator, architecture review)
- **Tried:** reading per-run outcome values with `candler show --evaluator <name@version>`, as D2's
  workaround said.
- **Happened:** `show` prints only status counts per evaluator, or per-cell rates with `--rates`
  (`crates/candler/src/commands/show.rs:88-111`). Values, weights and evidence appear only in
  `candler inspect <run>` (`commands/inspect.rs:197-298`). That command takes one run per call and
  lists every request's records, newest first.
- **Kind:** gap. **Severity:** costs. This entry corrects D2's workaround.
- **Workaround:** the battery joins `analyze --table runs` with one `inspect` per run.

## D9 (2026-12-03, coordinator, architecture review)
- **Tried:** encoding a count as a weight so that `analyze` would test it.
- **Happened:** a pass needs `num = den` (`docs/contract/outcome-record.md`, `outcome.weight_mismatch`),
  so a count can only be a `fail` with a weight. Candler has no test for count outcomes.
- **Kind:** gap. **Severity:** costs.
- **Workaround:** counts are tested only by the study battery.

## D10 (2026-12-03, coordinator, architecture review)
- **Tried:** giving an evaluator a cache directory under the store.
- **Happened:** the store-root variable is the one variable filtered out of the evaluator
  environment (`crates/candler-core/src/evaluation/engine/mod.rs:536-541`). Evaluator slots run in
  parallel, so a per-process limit is not a global one.
- **Kind:** friction. **Severity:** costs.
- **Workaround:** `COLGREP_STUDY_CACHE` is exported in the evaluate shell. Writes use an atomic
  rename, and a file-lock semaphore caps requests across processes.

## D11 (2026-12-03, coordinator, architecture review)
- **Tried:** reading the Read tool's path, offset and limit from the trace.
- **Happened:** `tool_call.argv` is filled only for Bash (`crates/harness-claude-code/src/parse.rs:414`).
  Other tools' inputs are only in the `raw` stream.
- **Kind:** gap. **Severity:** none if the `raw` `tool_use` frame resolves (probe P5).

## D12 (2026-12-03, coordinator, architecture review)
- **Tried:** making a counting evaluator depend on a probabilistic labeller.
- **Happened:** a dependency that ends without a pass turns every dependent outcome `blocked`,
  gates included (`crates/candler-core/src/evaluation/engine/write.rs:88`). A labeller outage
  would therefore erase the success gates.
- **Kind:** friction. **Severity:** costs.
- **Workaround:** `roles.labels` always passes and records failures as `unparsed`.

## D13 (2026-12-03, probe_cache)
- **Tried:** carrying the RiVault `no-cache` body field into Claude Code through Candler.
- **Happened:** neither Claude Code nor Candler's `[env]` can add a body field, and the three variables that
  would redirect Claude Code to another proxy are refused (`ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`,
  `ANTHROPIC_API_KEY`: `experiment.env_reserved`; `crates/candler-harness-claude-code/src/driver.rs:37`).
- **Kind:** gap. **Severity:** costs.
- **Workaround:** a `SessionStart` hook that adds a random nonce as additional context.

## D14 (2026-12-03, probe_cache)
- **Tried:** reading the cache state of a response from RiVault headers.
- **Happened:** the proxy exposes no cache header; a hit is visible only as an identical response id and a
  response duration near 10 ms against about 95 ms (`x-litellm-response-duration-ms`). Claude Code's own request
  body is byte-identical across sessions, so replicates of a cell are copies without a control.
- **Kind:** doc. **Severity:** costs (every replicate count would be wrong, silently).
- **Workaround:** compare response ids; the dry run must assert distinct ids across replicates.

## D15 (2026-12-03, probe_cache)
- **Tried:** writing a hook file for `hooks.claude-code.files` from a script on disk.
- **Happened:** the field takes the file's text inline; the experiment file cannot reference a file, so a
  script lives twice (on disk and in TOML) or only in the TOML.
- **Kind:** friction. **Severity:** none.
- **Workaround:** the TOML fragment holds the only copy; it is parsed with `tomllib` to test the text.


## D16 (2026-12-03, build_binaries)
- **Tried:** `colgrep init` in a linux/arm64 container with a fresh HOME (stock 1.8.5 and the fork).
- **Happened:** both binaries download ONNX Runtime from `github.com/microsoft/onnxruntime/releases/...v1.23.0/...`
  (`colgrep/src/onnx_runtime.rs`, `download_onnx_runtime`). Every github.com/microsoft/onnxruntime
  URL answers 404 today, so `init` stops with `Failed to download ONNX Runtime`.
- **Kind:** friction (colgrep, not Candler). **Severity:** costs.
- **Workaround:** the same 1.23.0 `libonnxruntime.so` taken from the PyPI wheel (sha256 of the wheel
  checked against PyPI), kept in the volume `colgrep-study-hf`, pointed at with `ORT_DYLIB_PATH`.
  The kit's image must bake that file, or every run fails offline.

## D17 (2026-12-03, build_binaries)
- **Tried:** running the built binary in `debian:stable-slim`.
- **Happened:** `--version` works, but the model download fails TLS (`unable to get local issuer
  certificate`): the image has no `ca-certificates`.
- **Kind:** friction. **Severity:** costs.
- **Workaround:** `runner` stage in `build.Dockerfile` (stable-slim plus ca-certificates).

## D18 (2026-12-03, build_binaries)
- **Tried:** reading a prebuilt index from a read-only mount (`COLGREP_DATA_DIR`), `search --no-update`.
- **Happened:** `Failed to create lock file .../.lock` and `Failed to open lock file
  .../index/merged_codes.lock: Read-only file system`. Search needs a writable index directory.
- **Kind:** gap. **Severity:** costs.
- **Workaround:** copy the index into a writable data dir (31-64 ms); see the leaf report.

## D19 (2026-12-03, build_binaries)
- **Tried:** reading section line spans from the fork's `colgrep --json`.
- **Happened:** the span is inflated against the db and the text output: `architecture.md` "Contracts &
  Invariants" is 1-1876 in `--json` and 1570-1570 in the db; colgrep_mcp `00-architecture_v0.md` is 88-239
  vs 88-88 (verifier's measures). `end_line` runs toward the file end or the next sections; `line` can be 1.
  Corrects the leaf report's earlier "line = 1 and end_line = file length". Source not investigated.
- **Kind:** bug (colgrep fork). **Severity:** costs if spans are read from `--json`.
- **Workaround:** read spans from the text output or the db.
## D20 (2026-12-03, probe_candler)
- **Tried:** `request.treatment` as a factor of two tag levels (`{ name, tag, source }` tables).
- **Happened:** it resolves and plans 2 cells; the two arms got different image ids and the agents read
  different files. `candler resolve` prints only the first cell and builds the extension image as a side
  effect (a `docker build`, with no way to ask for a plan only). The cell count is in `candler ls <file>`.
  The diet kit's comment that the treatment factor is refused is stale (as the architecture says).
- **Kind:** works, with a doc gap (the level syntax is in no contract page, only
  `crates/candler-core/src/runner/plan.rs:435`). **Severity:** none.

## D21 (2026-12-03, probe_candler)
- **Tried:** varying the Dockerfile itself by treatment tag.
- **Happened:** `isolation.build.dockerfile` resolves to a host path beside the experiment file and is
  read from the working tree; only `isolation.build.context = "treatment:<dir>"` is taken from the tag.
  A table level may carry only `name`, `tag`, `commit`, `source`: adding `prompt.values.arm` is refused
  `experiment.setting_as_factor`.
- **Kind:** friction. **Severity:** costs. **Workaround:** one Dockerfile; the per-arm binary and index
  are files in the tagged `docker/` context.

## D22 (2026-12-03, probe_candler)
- **Tried:** reading a Read call's path, offset and limit (D11 assumed only the raw stream held them).
- **Happened:** `trace.jsonl` holds every tool's input at `event.ext.input` (Read `file_path`, `offset`,
  `limit`; Write `file_path`, `content`; Bash `command`). Only Bash also has `kind.argv`. Output text is in
  `raw/stdout.jsonl.gz`, not `agent_stream.jsonl.gz`; `raw_ref.frame` counts data frames, so frame `n`
  is line `n+1` (the header is line 0). Read's result text is `N<TAB>text` per line.
- **Kind:** doc. **Severity:** none (corrects D11).

## D23 (2026-12-03, probe_candler)
- **Tried:** the uv plug-in environment as `docs/contract/plugin-manifest.md` describes it.
- **Happened:** `project` must be a subdirectory (`"."` is refused `plugin.manifest_invalid`, a file
  gives `resolve.preflight_failed` "Not a directory"); the command runs in the **project** directory,
  not the plug-in directory (`crates/candler-core/src/evaluation/engine/mod.rs:548`), so the plug-in
  module is not importable without `PYTHONPATH=..`; a path dependency in `uv.lock` is relative to the
  project directory, so the lock must be made in place.
- **Kind:** doc. **Severity:** costs (about six evaluate attempts). The manifest in the leaf report works.

## D24 (2026-12-03, probe_candler)
- **Tried:** `needs.metadata = ["prompt.values.question"]` (architecture A7).
- **Happened:** refused `evaluation.metadata_missing`: the path must be an exact path of the manifest's
  `comparable.values`, and `prompt.values` is stored as one object. `["prompt.values"]` delivers
  `{"prompt.values": {"question": "<id>"}}`. A run whose manifest lacks the path fails only its own request.
- **Kind:** doc. **Severity:** costs. **Workaround:** read `context.metadata["prompt.values"]["question"]`.

## D25 (2026-12-03, probe_candler)
- **Tried:** an `inputs[]` file with `audience = "evaluators"` and `at = "evalone.txt"`.
- **Happened:** the plug-in receives `context.inputs[i] = {kind, digest, path}` where `path` is an absolute
  scratch directory `…/workspace/inputs/<kind>/`, also for a single file; the file keeps its source name
  and `at` is ignored for evaluators.
- **Kind:** doc. **Severity:** none.

## D26 (2026-12-03, probe_candler)
- **Tried:** the A5 check, and the store-root filter of D10.
- **Happened:** the evaluator sees the key variable exactly when the evaluate shell exports it, and every
  other exported variable, including `CANDLER_STORE`. The filtered name is `CANDLER_STORE_ROOT`
  (`engine/mod.rs:210`, `:541`). No manifest field declares the variables a plug-in needs.
- **Kind:** gap. **Severity:** none for the study (corrects D10's wording).

## D27 (2026-12-03, probe_candler)
- **Tried:** reading the treatment (arm) of a run from `analyze` and `inspect`.
- **Happened:** neither `analyze` `runs[]` nor `inspect` carries it, and `needs.metadata = ["treatment"]`
  fails. It is in `manifest.json` `comparable.treatment` (an evaluator reads it through `needs.manifest`),
  in `analyze` JSON `comparisons[].levels` with the cell ids `a`, `b`, and implied by `isolation.image`.
- **Kind:** gap. **Severity:** costs (the S5 `arm` column needs a source).

## D28 (2026-12-03, probe_candler)
- **Tried:** `analyze --table runs --format json`, `candler ls` to list runs, and an evaluator state
  directory inside the store.
- **Happened:** `--format` is `text|csv` (JSON is the default record; `--table` needs `csv`); `ls` lists
  experiment files with `cells` and `runs` counts, not runs; `evaluation.workspace_unusable` "workspace
  … lies inside the store" when `XDG_STATE_HOME` is inside `CANDLER_STORE`.
  `analyze` covers every experiment one evaluator graded in the store, and `--experiment` is refused
  (`analysis.experiment_disagrees`) when they differ. `ls experiment.toml` reported `runs: 0` with two sealed
  runs of that file in the store.
- **Kind:** doc. **Severity:** costs.

## D29 (2026-12-03, probe_candler)
- **Tried:** the evaluator helper's models for a plug-in kind.
- **Happened:** `read_trace` records are pydantic models: the event kind is `rec.event.kind.root`,
  `rec.session` is a `RootModel` (`str()` of it prints `root='…'`, which still passes the evidence-ref
  pattern, so a wrong ref is accepted), optional fields are `MISSING` sentinels that `json.dumps` refuses
  ("Object of type sentinel is not JSON serializable", which became `not_measured` / `instrument_error`).
- **Kind:** doc. **Severity:** costs.

## D30 (2026-12-03, probe_candler)
- **Tried:** turning a `[fixed]` value into a one-level factor to get it into the manifest's factors.
- **Happened:** the cell digest did not change, so the job "started no run" and the old run was reused.
  A new level value is a new cell.
- **Kind:** friction. **Severity:** none.
## D31 (2026-12-03, corpus_questions)
- **Tried:** this leaf does not call Candler; it ran the study's own tooling (colgrep MCP, `rv_chat.py`).
- **Happened:** `index_build` takes one `path` string, not the `paths` array the brief names; on a worktree path of an indexed repo it seeded the new index from the main Candler index and reported 1,622 files deleted. `grep` in this shell is a function wrapping `ugrep -G`, so `-E` patterns silently returned nothing. MiMo-V2.6-Pro-RL spent 1,500 max tokens on reasoning in 6 of 24 first requests.
- **Kind:** friction. **Severity:** costs a re-run.
- **Workaround:** pass one path; use Python for regex scans; 4,000 max tokens for the retries.
## D32 (2026-12-03, battery_known_truth)
- **Tried:** the leaf's `candler analyze --experiment … --table runs --format json`.
- **Happened:** `--format` takes `text` or `csv`; JSON is the default record (key `runs`), and `--table` is read only with `--format csv` (`commands/analyze.rs`, `Format`, `Table`). Found in the source, confirmed by the probe.
- **Kind:** doc. **Severity:** none.
- **Workaround used:** `export.py` reads the default JSON `["runs"]`.

## D33 (2026-12-03, battery_known_truth)
- **Tried:** filling the `arm` column of S5 from `analyze` and `inspect`.
- **Happened:** neither shows the treatment. It is only in `<store>/runs/<run>/manifest.json` under `comparable.treatment.tag` (probe_candler). One dataset row therefore needs three reads: `analyze`, one `inspect` per run, one manifest per run.
- **Kind:** gap. **Severity:** costs.
- **Workaround used:** `export.read_arm`, one reader for the manifest, beside the other two.

## D34 (2026-12-03, battery_known_truth)
- **Tried:** keeping the newest request per expectation, as the leaf said "as `render_run` sorts them".
- **Happened:** an outcome carries no timestamp; the request id is a UUIDv7 and `inspect` lists the newest first within an expectation. The first record per (evaluator, expectation) is the current one, and a consumer has to know that convention.
- **Kind:** doc. **Severity:** none.
- **Workaround used:** `current_records` keeps the first record and refuses an expectation held by two evaluators.

## D35 (2026-12-03, experiment_kit)
- **Tried:** `candler resolve` on an experiment whose treatment `docker/` context holds the 148 MB colgrep binary, the pool and the encoder.
- **Happened:** `image_id` failed with "`docker` is larger than 67108864 bytes". The refusal does not say that the context of a tagged tree is capped at 64 MiB (`ARCHIVE_LIMIT`, `supervise/git.rs`, `tree_at` in `resolve/steps/identity.rs`), nor which tree it measured.
- **Kind:** gap. **Severity:** costs a redesign.
- **Workaround used:** the binary travels gzipped (17 MB; the tag diff is `docker/colgrep.gz`), the pool stays in the context (8 MB), and ONNX Runtime plus the encoder come from the local image `colgrep-study-assets:hf` through `COPY --from`, the same for both arms.

## D36 (2026-12-03, experiment_kit)
- **Tried:** a search with `colgrep` in the first sealed run, the index baked into the image at `/opt/colgrep/data`.
- **Happened:** "Failed to create lock file … Read-only file system": the agent container's root filesystem is read-only (`hardening()` passes `--read-only`), and colgrep locks inside its index even for a search. Nothing in `docs/contract` says that a fresh volume is mounted at `/opt/env` and filled by docker from the image (`CONTAINER_ENV`, `isolation/layout.rs`); it is the one writable place that carries image content.
- **Kind:** doc. **Severity:** costs a rebuild of both images.
- **Workaround used:** bake the index under `/opt/env/colgrep/indices` and set `COLGREP_DATA_DIR` in the Dockerfile, so no start step is needed.

## D37 (2026-12-03, experiment_kit)
- **Tried:** `candler run` right after the store and the uv state directory were deleted and re-created.
- **Happened:** twice, the job ended `failed` with `jobs.config_check_failed`: "invalid mount config … bind source path does not exist: /host_mnt/…/jobs/<job>/scratch/config-check/2/workspace". The third attempt, with no change, ran. The directory is created by Candler just before the `docker run`; a race with Docker Desktop's file sharing is the likely cause.
- **Kind:** friction. **Severity:** costs a retry (a failed job per attempt stays in `ps`).

## D38 (2026-12-03, experiment_kit)
- **Tried:** `candler evaluate suite.toml` a second time, after the plug-in had written `not_measured` for every `reads` outcome.
- **Happened:** it printed `{"counts":{}, …}` and graded nothing: a run whose outcomes are all present, whatever their status, counts as having "a complete outcome set". Only `--runs '*'` re-grades.
- **Kind:** friction. **Severity:** costs a confused minute.

## D39 (2026-12-03, experiment_kit)
- **Tried:** reading the agent's answer file in an evaluator kind as `context.root / artifact_files[i]["path"]`, the form of `__reports__/diet/audit/plugins/audit_file/audit_file.py`.
- **Happened:** `FileNotFoundError`: `root` is not where the artifact files are; each entry carries the served location in `abs`. The helper README says `path` is "relative to `root`" only for `ServedFile`.
- **Kind:** doc. **Severity:** costs a re-evaluate. The diet example reads the same way and is likely wrong.

## D40 (2026-12-03, experiment_kit)
- **Tried:** the classifier (RiVault `jev`) from the `tool-roles` plug-in, in the uv environment Candler builds.
- **Happened:** every call ended `unparsed`. uv picked its own CPython 3.13 (python-build-standalone), which does not use the system or miniforge CA bundle, so TLS to the RiVault endpoint failed with `CERTIFICATE_VERIFY_FAILED`. Calls from the same project with `uv run` used miniforge's Python and worked. A plug-in's stderr is not shown by `evaluate` and the outcome carries no reason, so the cause was only visible in a debug write. The manifest has no field to declare environment variables the plug-in needs (A5).
- **Kind:** gap. **Severity:** costs, and it is silent: the `unparsed` share reads as a classifier outage.
- **Workaround used:** export `SSL_CERT_FILE` (the host's bundle) in the evaluate shell, with the key variable; the study's `classify_residue` also prints the reason on stderr.

## D41 (2026-12-03, experiment_kit)
- **Tried:** declaring the study package as the plug-ins' `INSTRUMENTS`, so that a gate names the commit of its code (`outcome.instrument_dirty`, P12).
- **Happened:** the helper accepts only a git install or an editable one. A path dependency is refused (`helper.instrument_install_unsupported`), an editable one is always `dirty`, and a git dependency must name a commit that already holds the lock that names it, which cannot be written in one commit. The plug-ins therefore declare no instrument, and no outcome is tied to the kit's commit; only the discipline of committing before `evaluate` remains.
- **Kind:** gap. **Severity:** costs a weaker provenance than the architecture assumed.

## D42 (2026-12-03, experiment_kit)
- **Tried:** naming the two images `colgrep-study-<arm>` through the experiment.
- **Happened:** Candler names an image `candler-ext:<digest>` and `candler resolve` builds both arms' images (one `docker build` each) although it prints one cell. The names the study wants exist only as `docker tag` aliases made by hand.
- **Kind:** friction. **Severity:** none.

## D43 (2026-12-03, experiment_kit)
- **Tried:** adding one evidence note (the resolved classifier model) to the `roles.labels` outcome.
- **Happened:** the `reads` kinds read `prior[].outcome.evidence` as their only channel to `roles.labels`, parsing every note as a per-call JSON record. The extra note broke three of the eight `reads` expectations with `not_measured` (`JSONDecodeError`) while `roles.labels` itself stayed `pass`, so nothing at the producer showed it. The two kit guards that read `prior` built it by hand and missed it; a round-trip test (the producer's real output as the consumer's `prior`) now guards it. `battery/export.py` parses the same notes and needed the same fix.
- **Kind:** gap. **Severity:** costs a silent partial failure. A dependent kind has no structured channel to its parent: evidence strings are the contract, and nothing types them.

## D44 (2026-12-03, experiment_kit)
- **Tried:** the verifier's read of the kit against the approved plan.
- **Happened:** three gates (`located_file`, `file_f1`, `line_jaccard`) were computed from the paths the agent read, not from the locations it cites, as the plan says; the drift entered in the v1/v2 S3 text and was copied into the kit. Read paths differ by arm (Q1 and Q5 count reads), so it would have confounded the success gates with the outcome. No Candler fault; the study's own plan had two versions of one definition. Restored to cited locations (`{"answer", "locations": [{"path", "lines"}]}`), dated in the `analysis-plan.md` evolution log; the two sealed runs, made before locations existed, now fail `located_file` (they cite nothing), as intended.
- **Kind:** friction (process). **Severity:** would have biased Q1 and Q5 had it reached data.

## D45 (2026-12-03, experiment_kit)
- **Tried:** making the evaluate prerequisites (D-6: key variable, CA bundle, cache directory) fail before any plug-in runs, and stamping the kit commit (D-7).
- **Happened:** neither has a place in the manifest, so both live in a shell function (`commands.sh evaluate`): it checks the variables by name, tests TLS to the classifier endpoint, and appends `{kit_commit, kit_dirty, args}` to `<store>.evaluations.jsonl` beside the store. Nothing stops a bare `candler evaluate` from skipping them.
- **Kind:** gap. **Severity:** costs a discipline instead of a gate.

## D46 (2026-12-03, experiment_kit)
- **Tried:** re-evaluating the two sealed runs after the plug-ins' code changed, with the plug-in version still `0.1.0`.
- **Happened:** `--runs '*'` stores new outcomes under the same `tool-roles@0.1.0` and `reads@0.1.0`; the old ones stay in the store beside them (newest first in `inspect`), and an `analyze` or export of that evaluator name has no way to say which code made which. The first row of D-7 again, seen from the other side: only a version bump separates code states, and the bump is a human act.
- **Kind:** gap. **Severity:** costs, until the dry run's store is evaluated once at a clean commit.


## D47 (2026-12-03, dry_run)
- **Tried:** `candler run experiment.dry.toml` in the background, to wait for its exit, as the leaf and the waiting skill say.
- **Happened:** `run` prints a job id and exits 0 after 5 s; the 24 runs go on in a detached job. The exit of the task says nothing about the runs. The wait has to be `candler watch <job>` (it ends with the job, exit 0 even though a run was capped) or `candler ps` (`ended (completed)`, `24/24`); `ps` counts `runs done/total` and the total grows while the job schedules.
- **Kind:** doc. **Severity:** costs (a first wait on the task would have ended at once as a false "done").

## D48 (2026-12-03, dry_run)
- **Tried:** `candler analyze --evaluator reads@0.1.0 --experiment kit/experiment.dry.toml`.
- **Happened:** refused (manifests record `request.treatment`, the file expands `request.treatment.tag`). A known Candler bug; the bare `analyze --evaluator reads@0.1.0` works here (D54); the root fix is upstream. **Kind:** gap, no severity for the study.

## D49 (2026-12-03, dry_run)
- **Tried:** `kit/commands.sh evaluate --runs '*'` with the key variables, cache, CA bundle and store exported, `candler` not on the PATH.
- **Happened:** the prerequisites passed, the stamp line was appended to `<store>.evaluations.jsonl`, then `candler: command not found` (the script runs `${CANDLER:-candler}`). The failed attempt left one stamp with no evaluation behind it; the second call (`CANDLER=<abs path>`) is the one that graded. 24 runs: 11 s, with 92 residue calls classified by the RiVault classifier (4 in flight at most) and none `unparsed`.
- **Kind:** friction (kit). **Severity:** none, but the stamp file has a line without an evaluation; read the last line.

## D50 (2026-12-03, dry_run)
- **Tried:** the first real use of the `locations` request in the prompt, with two models.
- **Happened:** every run that wrote an `answer.json` wrote valid `locations` (20 of 20, one gold file each time). The four runs without a citation had no answer file at all: they hit the 40-turn cap. The cap, not the request, is what costs `located_file`.
- **Kind:** friction (none at the instrument). **Severity:** none.

## D51 (2026-12-03, dry_run)
- **Tried:** the blind read-counting sample (200 calls of the dry slice, `kit-store` and the probe).
- **Happened:** the two models mostly grep: of 259 usable calls, grep 128, residue 91, Read 17, cat 14, sed 6, awk 1, head 0, so only 28 calls carry a read event and the classifier labelled no read of a pool file (5 of its 81 sample calls read the agent's own `answer.json`). κ and extent for classifier labels cannot be tested on this slice.
- **Kind:** gap (study design). **Severity:** costs a decision at the gate.

## D52 (2026-12-03, dry_run)
- **Tried:** `roles.label_call` on shell commands with a redirect on a non-final pipeline stage.
- **Happened:** `grep x f 2>/dev/null | head`, `cat f 2>/dev/null | head -20`, `find . 2>/dev/null | head`, `ls /x 2>/dev/null | head` all come out as role `other`, src `residue` and go to the classifier; `grep x f 2>/dev/null` and `grep x f | head 2>/dev/null` do not. 73 of the 81 classified sample calls are of this kind. Not a Candler fault: a gap in the study's `roles.py`, found by the blind comparison.
- **Kind:** friction (study code). **Severity:** costs classifier calls and puts a table-decidable read at the classifier's mercy.

## D53 (2026-12-03, dry_run)
- **Tried:** the redirect-before-pipe fix on `cd /srv/corpus && grep … 2>/dev/null | head`.
- **Happened:** the grammar (tree-sitter-bash) binds the redirect to the whole list on the left of the pipe, so the pipeline stage is one redirected statement that holds `cd d && cmd`; the first fix still sent 45 such calls to the classifier. A stage that holds a list is its last command (the one that feeds the pipe), the earlier ones are pipelines of their own. Not a Candler fault; study code.
- **Kind:** friction (study code). **Severity:** costs a second pass over the labels.

## D54 (2026-12-03, dry_run)
- **Tried:** a bare `candler analyze` on `store/`, the workaround for the refused `--experiment` form.
- **Happened:** refused as well (`analysis.mixed_evaluator_versions`): the store holds outcomes of two evaluators, `reads@0.1.0` and `tool-roles@0.1.0`, and a bare call wants one. `candler analyze --evaluator reads@0.1.0` works: 12 cells, 5 comparisons (3 question pairs, 2 models, 2 arms), Holm over each family of two gates and two quality measures; for the arms `answer_correct` 9 of 12 against 11 of 12 (Holm 0.56), `located_file` 12 of 12 against 12 of 12, `file_f1` 24 of 43 against 24 of 27 (Holm 0.34), `line_jaccard` 13 of 33 against 15 of 54 (Holm 0.99); nothing rejects.
- **Kind:** doc. **Severity:** none: it is the call `battery/export.py` already makes.

## D55 (2026-12-03, questions_48)
- **Tried:** the colgrep MCP `search` with `pattern` and no `limit` as the uniqueness screen over the pool (`kit/pool/files`), for six answer keys.
- **Happened:** a regex pre-filter over the heading-less paper sections matched whole-paper units, so a key such as `3.12` returned 24 hits, 22 of them unrelated sections ranked by the semantic part, and an anchored phrase that is on one line (`\(1\.4, ?0\)`, `884 lines`) returned none because the converted papers break sentences across lines. About 30 kB of JSON per call. The screen of record stayed `check_duplicates` plus a whole-pool scan of `lines.sqlite` for each key. `index_build` of the pool again seeded from the main Candler index and reported 1,622 files deleted.
- **Kind:** friction (tooling). **Severity:** costs; the colgrep screen cannot decide uniqueness on the paper stratum.

## D56 (2026-12-03, full_run)
- **Tried:** reading why 8 of 1,447 attempts were sealed `invalid (gateway)`, `ended_by: gateway_error`.
- **Happened:** 7 of them are runs killed by the 900 s per-run wall (exit 143, 900.4 to 900.7 s), all on google/gemma-4-26B-A4B-it; the one opened made 22 requests with no failed one in the gateway census, then streamed thinking tokens until the wall. A killed session has no result line, so its trace has 0 tokens, and `classify_end` rule 7 ("trace with 0 tokens → gateway") fires before `qualify` turns the expiry into `cap: wall`. The run is then retried as a gateway fault, which censors the slowest runs; only one attempt (DeepSeek-V4-Flash, 73 s, exit 1) was a real gateway fault.
- **Kind:** bug. **Severity:** costs: the study adds a sensitivity row (wall kills counted as failures); a reader of `ended_by` alone would blame RiVault.

## D57 (2026-12-03, full_run)
- **Tried:** the retry of a gateway end.
- **Happened:** a gateway end is retried once, on the first attempt only (`gateway_retry`); `paper-deep-03` r3 base failed both attempts at the wall, so that replicate has no valid run and the job still ended `completed`. Documented in the code, but nothing in `ps`, `watch` or the job end says a replicate is missing; it took a pass over the manifests.
- **Kind:** gap. **Severity:** costs (the accounting needs a script over `runs/*/manifest.json`).

## D58 (2026-12-03, full_run)
- **Tried:** `kit/commands.sh evaluate --runs '*'` on the full store, with the uv state directory the dry run had used.
- **Happened:** refused at once, `plugin.describe_failed`: `tool_roles` could not import `colgrep_study`. Candler keys a plug-in environment by its lock digest and reused the dry run's, whose editable `.pth` pointed into the `cms-dry_run` worktree, removed since. The lock (a relative path source) had not changed, so the key did not either. Removing the two environment directories by path made Candler rebuild them (about 40 s).
- **Kind:** bug (an editable path source is resolved to an absolute path that the environment key does not cover). **Severity:** costs a restart; the refusal names the plug-in but not the stale path.

## D59 (2026-12-04, full_run)
- **Tried:** reading Candler's arms comparison of `success.line_jaccard` (a weighted outcome) in `analyze` JSON.
- **Happened:** one record carries `diff` −0.019 with interval [−0.046, −0.002] and `interval_reading: "effect"`, next to `p` 0.21 and `reject: false`. The interval (bootstrap of the pooled ratio Σnum/Σden) and the permutation test disagree, and nothing in the record says which one the reading follows; the pooled ratio also weights runs that cite many lines.
- **Kind:** friction (presentation). **Severity:** cosmetic for this study (not a primary measure); a reader could cite the interval as an effect the test does not support.
