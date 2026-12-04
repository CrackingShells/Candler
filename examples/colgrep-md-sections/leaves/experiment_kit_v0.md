# Leaf report: assemble/experiment_kit (v0)

Leaf `__roadmap__/colgrep_md_sections/assemble/experiment_kit.md`, branch `study/experiment_kit`, 2026-12-03.
Candler is the `candler 0.20.0` binary `probe_candler` built (df2fbd27); the harness inside the images is
Claude Code 2.1.311. Models are named alias → real name as `rv_models.py` printed them on 2026-12-03
(saved in `<study-dir>/rv_models_2026-12-03.txt`, beside `kit-store/`, v2 K4):

| Alias | Real model |
|---|---|
| `RiVault/Reasoning-Small` | Qwen/Qwen3.8-27B |
| `RiVault/Instruction-Small` | google/gemma-4-26B-A4B-it |
| `RiVault/Agentic-Medium` (used for DeepSeek; `Reasoning-Medium` has the same backing) | deepseek-ai/DeepSeek-V4-Flash |
| `RiVault/Instruction-Medium` | nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B |
| `RiVault/Reasoning-Large` | XiaomiMiMo/MiMo-V2.6-Pro-RL |

## Spec defects and schema impact (read first)

| # | Where | What is wrong or changed | Done |
|---|---|---|---|
| 1 | Leaf Step 1, v2 K2 | Candler refuses a tagged `docker/` context of 64 MiB or more (`ARCHIVE_LIMIT`). The binary alone is 148 MB, so the tag diff cannot be `docker/colgrep` | The binary travels as `docker/colgrep.gz` (17 MB), so `git diff --name-only colgrep-base colgrep-with-md-matches` prints exactly `docker/colgrep.gz`. The pool (8 MB) is in the context. ONNX Runtime and the encoder come from the local image `colgrep-study-assets:hf`. D35 |
| 2 | v2 K2 | "A start step copies the index into a writable data dir" is not needed, and a start hook would be a second hook in the table. The root filesystem is read-only, but Candler mounts a fresh volume at `/opt/env` and docker fills it from the image | The index is baked under `/opt/env/colgrep/indices` (`COLGREP_DATA_DIR` in the Dockerfile). Measured: both arms search with no start step. D36 |
| 3 | v2 A7 | One evaluator input `kind = "study"` holds three files. `inputs[]` cannot repeat a kind, and a directory kind would copy `pool/files/` (8 MB) into every request | Three kinds, each one file: `questions`, `manifest`, `lines` (probe_candler row 3 allows it). Each is a directory holding the file under its own name |
| 4 | S5 dictionary | The `model` column lists real names, but Candler stores the alias, so `study_contract.py check` fails on real data (`RiVault/Instruction-Small` outside the allowed values) | `export.py` maps the five aliases to the real names (`MODEL_ALIASES`; a real name passes through) |
| 5 | S3 v2 | `success.hedged` | The dictionary, `export.py` and `simulate.py` gain the `hedged` column. The simulator fills it with 0 and draws nothing, so no recorded known-truth number changes. These are the only battery edits |
| 6 | P12, A5 | A gate cannot be tied to the commit of the kit: the helper accepts a git install or an editable one only, and an editable install is always dirty. The plug-ins declare no instrument | `commands.sh evaluate` appends the kit's `git rev-parse HEAD` and a dirty flag to `<store>.evaluations.jsonl` beside the store (verifier item 11). D41, -11 |
| 7 | A5 | The classifier needs the RiVault CA. uv's own CPython in the plug-in environment does not have it, and the failure reads as `unparsed` | The evaluate shell exports `SSL_CERT_FILE` with the key variable. D40 |

## Images

| Item | Value |
|---|---|
| Treatment repo | `kit/treatment_repo/` (git-ignored, 61 MB), made by `sh kit/commands.sh make_treatment`: one common commit (skill, pool), then one commit and one tag per arm; no Dockerfile in any tag (Candler reads `treatment/docker/Dockerfile`), and `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` fixed at 2026-12-03T00:00:00Z so the tag commits have reproducible SHAs |
| Tags | `colgrep-base` (stock 1.8.5), `colgrep-with-md-matches` (fork 1.8.5+cs.1) |
| Tag diff | `git diff --name-only colgrep-base colgrep-with-md-matches` → `docker/colgrep.gz` |
| Dockerfile | `kit/treatment/docker/Dockerfile`, one file, read from the working tree by Candler (`isolation.build.dockerfile`), `FROM ${BASE}` (Candler's env image) |
| Images | `colgrep-study-colgrep-base` (1.18 GB, 344 MB content) and `colgrep-study-colgrep-with-md-matches` (1.23 GB, 362 MB), aliases of Candler's `candler-ext:<digest>` |
| Checked in each image | `colgrep --version` = `1.8.5` and `1.8.5+cs.1`; `sha256sum /usr/local/bin/colgrep` = `b2dc9fa6…` and `59dc0911…`, the values of `binaries.json` (the gunzipped binary is byte-identical) |
| Build | `candler resolve kit/experiment.toml`, about 90 s for both images (BuildKit layers cached; `colgrep init` over the pool 36 s base, 45 s fork); Docker lock taken and released for each of the two builds |
| Index | 588 of the 690 pool files are indexed (colgrep takes the supported types); 403 md documents (base) against 4,206 md sections (fork), 1,119 code units in both. Re-measured on the real pool: `binaries.json` drops `"pool": "provisional"`, its counts stand, and `index_bytes` and `index_s` are re-measured (27.6 MB, 36 s; 56.4 MB, 45 s) |
| Writable index | docker fills `/opt/env` per container, so each run starts with its own copy of the index (27 MB or 54 MB) |

## Experiment

- `kit/make_experiment.py` writes `kit/experiment.toml` from its owners: `prompt_levels()` reads the 24
  prompts and ids from `questions.toml`; `hooks()` merges `kit/hooks/hook.json` (what
  `colgrep --install-claude-code --hook-mode colgrep` wrote with the stock binary, in a container with a
  scratch HOME and a stub `claude`) and the nonce hook of `kit/cache/experiment.fragment.toml` into the one
  `hooks.claude-code` table. `--check` fails when the file is stale; `--sealed` writes the one-model,
  one-question cut used for the first runs (`experiment_sealed.toml`, git-ignored).
- `candler ls kit/experiment.toml` reports `"cells":240`, so 720 runs with 3 replicates: 5 models × 24
  questions × 2 arms. `model.id` is a factor of the five aliases; `prompt.values` is a factor of 24 table
  levels `{question, text}` and the template is `{text}` plus the K3 sentence; `request.treatment` has the
  two tags with `source = "treatment_repo"`.
- The answer file is `/work/outputs/answer.json`, a JSON object `{"answer": ..., "locations": [{"path", "lines": "a-b"}]}`
  (K3: "the answer alone, with its unit if it has one", and the places that show it; the sentence is identical in both arms). The prompt names `/srv/corpus` as the place of
  the documents. 3 replicates, `max_parallel = 4`, 40 turns, 900 s, `bypassPermissions`.
- Evaluator inputs: three kinds (defect 3). The suite is `kit/suite.toml`: `roles.labels`, then the eight
  `reads` expectations with `depends_on = ["roles.labels"]`; the roles are as in S3 v2.
- **Identity across arms** (the two sealed runs' manifests, `comparable.values`): the only differing paths
  are `isolation.image` and the treatment; `hooks` is byte-equal (sha256 prefix `5ab31ecf9191`), as are
  the nonce script and the prompt template. `run-nonce:` is in both runs' `context_start` and differs per
  run, on Claude Code 2.1.311 (probe_cache's open item 5: the hook shape works).

**P15: which colgrep output agents see.** Through the hooks the agent runs `colgrep "<query>" [path]`
from Bash and reads the **text** output: one `path:first-last  name` line per unit, true spans (the fork's
sections: `doc-04.paper.md:1052-1097  doc-04.paper.md`; stock: `….md:1-1899` for the whole document).
In 33 colgrep calls over the two arms no agent used `--json`; SKILL.md lists it once. So the section hits
look to the agent as the true spans, and the `line = 1` inflation of the fork's `--json` does not reach
this study. The session-hook text is the same in both arms.

## Guards

`uv run --project kit/colgrep_study pytest kit/colgrep_study/tests`: 110 passed in 2 s (the guards run on
the real pool and skip when `lines.sqlite` is absent; the tag guards skip when `treatment_repo` is not
staged). `battery`: 32 passed, 1 skipped. Besides the cases listed under §Bites: a pipe, an `&&` chain,
a glob loop, `xargs cat`, `find -exec`, `python -c`, heredoc, redirect and dup; Read past EOF shows
nothing; a truncated output is partial; grep output with `path:n:` prefixes is aligned; the classifier
cache replays, a failure leaves no cache file, the semaphore holds 4 slots, the wording version keys the
cache; the grading rule is the object in `check_questions` (its own `GRADER_CASES` are imported and run
through `colgrep_study`, not copied); `trace_calls` is tested on a small real fixture
(`tests/fixtures/md_run`, three calls from the md-arm run, one of them `Read offset=900 limit=200`);
`test_homes.py` asserts that the battery's separate copies of the event keys, shown keys, S3 ids, arm
names and model aliases match the kit's. **Alignment time on the real pool:** 20.5 ms per call on the
largest file (7,405 lines, operand named), 13.9 ms with no operand; the budget is 50 ms.

## Evaluate on real runs

Two sealed runs, one per arm, from `experiment_sealed.toml` (gemma-4-26B-A4B-it, `paper-deep-05`, 1
replicate), in their own store `kit-store/`. Both gave the correct answer `0.75`. They were sealed
before locations existed, so this is a **re-evaluation** at kit commit `d4b9408a` (clean; the stamp is the
last line of `kit-store.evaluations.jsonl`), through `commands.sh evaluate --runs '*'`; no run was repeated and
no image rebuilt for it. The grading changes of the second pass moved neither result (still 12 pass, 6 fail).

| | colgrep-base | colgrep-with-md-matches |
|---|---|---|
| Turns, wall | 38, 74 s | 12, 30 s |
| Calls | 36 Bash (23 grep, 11 colgrep), 1 Read | 7 Bash (5 colgrep), 2 Read, 2 malformed tool names |
| `roles.labels` | search 34, list 1, read 1, write 1; 37 by table, 0 classified | search 5, list 1, read 2, other 2, write 1; all by table |
| Search keys | `bash.grep` 30, `colgrep.query` 8 | `colgrep.query` 5 |
| `reads.events` | `read_tool.md.partial` 1 | `read_tool.md.partial` 2 |
| `answer_correct` | pass | pass |
| `located_file`, `file_f1`, `line_jaccard` | **fail**: cited 0 files (no `locations` in the answer file) | **fail**, same reason |
| `hedged` | 0 | 0 |

(One model and one question: this shows that the plug-ins work, not an effect. The three location gates
fail by design, and the evidence says why: the agents of these runs never saw the `locations` request.)

- 18 records: 12 pass, 6 fail (the three location gates of each run). The `roles.labels` evidence ends with
  `classifier model: …`, the `jev` default of the using-rivault configuration (google/diffusiongemma-26B-A4B-it
  at the time), resolved at label time and recorded whether or not a residue was sent.
- No residue call occurred in these runs, so the classifier path is exercised by the earlier throwaway run
  (with key and CA: `classifier:list`, cached under `$COLGREP_STUDY_CACHE/<sha256>.json`; key unset and
  cache cleared: `unparsed`, `roles.labels` still `pass`) and by the committed guards of the stub.
- `battery/export.py` wrote 2 rows and `study_contract.py check` printed `RESULT=OK` (2 rows against 44
  variables), on the re-evaluated store.
- The stamp `{kit_commit, kit_dirty, args}` is in `kit-store.evaluations.jsonl` (the earlier lines hold
  the pre-rebase hashes `19ebe9e9` and `e001619d`, now `1f82f7ab` and `627f34e8`; the last is `d4b9408a`)

## Footprint

- **Time:** images about 90 s once (cached layers), `candler resolve` 3–5 s afterwards; `make_treatment`
  7 s; guards 0.9 s; evaluation about 1 s per run; sealed runs 4–74 s.
- **Memory:** evaluation peaks at 47 MB for `candler`; plug-in processes are small (one fork per
  expectation, so the alignment is computed 8 times per run, 14–20 ms each).
- **Disk, still existing:**
  - `kit/treatment_repo/` 61 MB (git-ignored);
  - `kit-store/` 36 MB and `kit-state/` 18 MB under `<study-dir>/`
    (the two sealed runs and the uv environments), and
    `rv_models_2026-12-03.txt` beside them. **They are kept until the coordinator has read this report** and removed
    after: the dry run uses its own store, because the sealed runs belong to the reduced experiment;
  - the images `colgrep-study-colgrep-base`, `colgrep-study-colgrep-with-md-matches` (kept for the dry
    run, as the leaf says), `colgrep-study-assets:hf` (191 MB, needed to rebuild them) and their
    `candler-ext:<digest>` names;
  - the earlier leaves' `colgrep-study-runner` image, the `colgrep-study-hf` volume and the BuildKit
    cache ids (untouched).
- **Removed:** the throwaway store and cache of the classifier test, the scratch directory
  `scratch/experiment_kit/`, `kit/experiment_residue.toml`, `kit/experiment_sealed.toml` (regenerate with `--sealed`), `kit/colgrep_study/.venv`, the first images of
  the read-only index and the scratch containers (`docker ps -a --filter name=colgrep-study` lists none).
- **Cost:** three sealed runs by Claude Code's own estimate, $0.62 (0.19, 0.41 and 0.03; not a bill, and
  RiVault tokens are near-free); one classifier request per distinct residue; at most 1 RiVault request in
  flight at any time.

## Reused

- Candler's binary, the `candler-evaluator` helper (`read_trace`, `KINDS`, `KIND_SPECS`) and the probe's
  uv plug-in shape; the diet audit's `commands.sh` shape and the `treatment:docker` build route.
- The earlier leaves' files, unchanged: `binaries.json` (two fields re-measured), `pool/`,
  `questions.toml`, `check_questions.py` (grading, imported by `colgrep_study.grade`), `build_pool.split_lines` and
  `line_hash` (imported by `colgrep_study.align`), `cache/experiment.fragment.toml`, the Docker volume
  `colgrep-study-hf` and `colgrep-study-runner`, `battery/export.py`.
- `tree-sitter` + `tree-sitter-bash` for the shell, `shlex` for operand words, `tomli-w` for the
  experiment file, RiVault's `rivault` library and its JEV pick-one route (`using-rivault`), the stock
  `colgrep --install-claude-code` for the hook files and the SKILL.md (the treatment's skill is that file).
- Nothing was written twice: `outcomes.py` is the one addition to the five modules the leaf names, and it
  holds what both plug-ins build (`reads` never imports `roles` or `labels`).

## Verifier

The coordinator's verifier found these; each row is its resolution (commits in the table below it).

| # | Finding | Resolution |
|---|---|---|
| 1 | Pipeline roles: a pattern filter was treated as a limiter, so `cat f \| grep x \| head` and `head -50 f \| grep foo` read as reads | `roles.py`: limiters are only head, tail, nl, `cat -n`/`cat` with no operand in a pipe, cut, sort, uniq, less, more (and a few shape-only ones); grep, rg, `awk '/re/'`, `sed -n '/re/p'` are producers with role search, alone or downstream. A compound list labels each pipeline and attributes each file to the pipeline that names it; an unattributable output never turns a search pipeline's files into reads. Required results all hold (`sed -n '10,40p'` read, `cat f \| head -40` one partial read, `sort f` read) |
| 2 | A residue mentioning colgrep went to the classifier | Labelled by table (`search`, `colgrep.<sub>` or `colgrep.query`); a stub `ask` that fails on "colgrep" guards it |
| 3 | Read-tool lines were aligned, not taken from the call | `align.read_tool_shown` uses `Call.file` (`startLine`, `numLines`, `totalLines`), no alignment; Bash alignment keeps the best-supported offset group per path and never extends over blank or repeated lines. Fixture from the md run: `Read offset=900 limit=200` is exactly 200 contiguous lines |
| 4 | Cited locations had drifted to read paths | Restored (D44, `analysis-plan.md` evolution log). `grade.py` computes `located_file`, `file_f1`, `line_jaccard` from `locations` against gold; missing or malformed locations cite nothing and the evidence says why. `make_experiment.py` asks for `locations`, `experiment.toml` regenerated, `--check` passes. The read-based numbers were **not kept**: they are not free (a second set of three gates and a battery column), and the `reads.events` evidence already holds every (call, file, lines) a later analysis could want |
| 5 | Guards that let bugs through | Seven new or tightened guards, §Bites. `MIN_ANCHORS` now has one home: a hard-coded `anchors < 3` in `outcomes.py` hid the default, so the fallback bite passed until it was removed |
| 6 | Classifier input | The classifier is sent the call's command (1,000 characters) and output (1,500). **The pick-one shape returns a role only, not the producing stage**, so a classified call has stage `unknown` and search key `bash.unknown`, never `bash.`. Recorded here as the choice asked for |
| 7 | `evaluate` prerequisites | `commands.sh evaluate` fails before calling candler, with the missing name and never the value, on: the classifier key variable (named by `rv_config.py var jev`), `COLGREP_STUDY_CACHE`, `SSL_CERT_FILE` (an existing file), `CANDLER_STORE`, and TLS to the classifier endpoint. The plug-in's stderr reason goes through rivault's `redact()`. The model is read from the using-rivault configuration at call time (not hard-coded) and recorded in the `roles.labels` evidence |
| 8 | Copies of keys, ids, aliases | The kit owns them; `test_homes.py` parses `battery/export.py` with `ast` and asserts the copies match (event keys, shown keys, S3 ids, arm names, aliases, dictionary values) |
| 9 | Treatment tags | No Dockerfile in the tags, fixed author and committer dates, the "380 MB" comment now says 61 MB, `roles.ROLES` and other unreferenced code removed (a scan of the package finds none). Images were not rebuilt: `candler resolve` under the Docker lock reused the cached layers and both image ids are unchanged; `colgrep --version` 1.8.5 and 1.8.5+cs.1, sha256 `b2dc9fa6…` and `59dc0911…`; the tag diff is exactly `docker/colgrep.gz` (guarded) |
| 10 | pytest collected `treatment_repo` | `kit/conftest.py` (`collect_ignore`) and `norecursedirs` in the package's `pyproject.toml` |
| 11 | No kit commit stamp | `commands.sh evaluate` appends it (commit, dirty flag, args) beside the store |

Found while resolving them, both mine and fixed: the new model note in the `roles.labels` evidence broke
three `reads` expectations (`not_measured`) and would have broken `export.py` (D43; round-trip
tests added in the kit and the battery).

Commits since `4ddcc6b4`: `97092881` (fixes 1-4, 6, 8-11), `8aec48b9` (anchor floor, cache-less
classifier), `82fb0191` (evaluate and tag guards), `1f82f7ab` (model in the evidence), `627f34e8` (read back
only per-call notes), `c18f7599` (export tolerates the note), and the commit holding this report.

### Second verifier pass

Ten of eleven items were resolved at the first pass; the second pass left these, all fixed in `d4b9408a`
(the first pass's commits were rebased by the coordinator for the trailer: 97092881, 8aec48b9, 82fb0191,
1f82f7ab, 627f34e8, c18f7599, fdcdc23b).

| # | Finding | Resolution |
|---|---|---|
| F1 | The colgrep check in `label_notes` was case-sensitive: `COLGREP_BYPASS=1 ...` or `Colgrep 1.8` reached the classifier | Compared in lower case on the command and the output; the guard's stub refuses any case, with a capitalised command and output |
| F2 | No test of a repeated non-blank line next to an anchor | Added (a real pool pair); it asserts the repeated line is not claimed |
| F3 | No mixed citation case | `located_file({"a","c"},{"a"})` is true, asserted |
| F4 | `hedged` in `success_outcomes` unasserted | One hedged and one unhedged answer, asserted on the count |
| F5 | `search_calls` and `shown_chars` untested on two search pipelines and on a read-plus-search call | `grep x a; grep y b` counts 2 and attributes search chars; `grep x a; cat b` counts one search, one read event, no search chars |
| F6 | The stderr reason was not tested to pass through `redact()` | A fake rivault module and a fake secret; the secret is absent from stderr |
| F8-F10 | Parsing | `"a-b,c-d"` split on commas; a leading `L` stripped (`L10-L20`); paths cleaned after removing `/srv/corpus/` (`//`, `./`, `x/../` collapse; a path that escapes the pool keeps its `..` and is never gold); a range on an outside-pool path is cut at `MAX_CITED_LINES` (10,000, documented in `grade.py`); an empty `locations: []` says "locations is empty" |
| F12 coverage | Coverage was shown lines over `lines` | Now shown non-blank lines over the manifest's `nonblank`, as the plan says. The 0.94 and 0.95 guards are rebuilt on that definition: prefixes ending on a unique non-blank line, the last one below 0.95 is partial and the first at or above is whole; `extent(0.94)` and `extent(0.95)` stay asserted |
| F12 anchors | The rule is "3 distinctive anchors at a consistent offset", not "3 consecutive" | **Kept, as a decision.** Reason: output is often cut by `head`, `sed` ranges, a `grep` context or the tool's own truncation, so anchors are not consecutive in what an agent sees; requiring 3 lines that are unique in the pool and agree on one offset into one file already excludes a coincidental match (two files sharing a distinctive line is rare, three at the same offset is not a coincidence), and a consecutive run would drop partial reads. A line is added to the `analysis-plan.md` evolution log (2026-12-03, no data) |
| F11 | `cat f \| tee g \| head` | **Documented, no code change:** it is labelled `write` (`tee` writes a file), so it counts as neither read nor search. A pipeline that saves what it prints is rare in these runs; the cost is an undercount of one read for that call, in both arms |
| F13 | Stale hashes in this report | Replaced by the current ones above; the final evaluation is stamped `d4b9408a` |

## Bites

Each bug was injected into the committed source, the suite run, and the file restored by `git checkout`
(committed first, as a checkout of uncommitted work is refused). "Failing" is the first guard to fail.

| Injected bug | Where | Failing guard |
|---|---|---|
| every reader stage of a pipe counted | `roles.producing_stages` returns all stages with a role | 4 failed: `test_a_pipe_of_readers_counts_once_by_its_producer` and 3 more |
| extent from flags | `ext = "partial" if asked else "whole"` | `test_a_whole_read_is_whole_and_a_truncated_one_is_partial_whatever_the_flags` |
| `cat -n` output matched without stripping prefixes | `strip_prefixes` returns its input | 4 failed, first `test_a_cat_n_output_is_matched_after_its_prefixes_are_stripped` |
| `wc -l f` counted as a read | `ROLE_TABLE["wc"] = "read"` | `test_wc_and_friends_are_not_reads` |
| a re-read of the same file dropped | skip a shown path already in `read_paths` | `test_a_re_read_of_the_same_file_counts_again` |
| `hedged` exported as a constant | `battery/export.py::_hedged` returns 1 | `test_hedged_is_read_from_the_descriptive_counts_record` |
| WHOLE 0.95 to 0.5 | `align.WHOLE` | `test_extent_is_whole_from_95_percent_of_the_lines` (cases at 0.94 and 0.95) |
| fallback `MIN_ANCHORS` 3 to 1 | `align.MIN_ANCHORS` | `test_without_an_operand_a_read_needs_three_distinctive_lines` (first passed: a second `anchors < 3` in `outcomes` hid it; removed) |
| cache key ignores the command / the output | `labels.cache_key` | `test_the_cache_key_depends_on_the_command_the_output_and_the_wording` (both) |
| `label_notes` never uses the classifier's role | `role="unparsed"` | `test_the_classifiers_role_is_the_role_of_the_call` and 1 more |
| ask failure escapes `classify_residue` | `except` narrowed | `test_a_failure_or_an_unknown_label_is_none_and_leaves_no_cache_file` |
| a failure outside `ask` (no cache directory) escapes `label_notes` | `except` narrowed | `test_roles_labels_passes_and_labels_unparsed_without_a_cache_directory` (new; the first bite of this shape passed) |
| answer taken from the last value | `check_questions.answer_matches` `vals[-1]` | `test_the_graders_own_cases_hold_through_colgrep_study` (4 cases failed) |
| a pattern filter is a limiter | `roles._stage` `limiter = True` | 4 failed: `test_a_pattern_filter_is_a_search_and_its_files_are_no_read_events` and 3 more |
| a colgrep residue goes to the classifier | `outcomes.label_notes` | `test_a_call_that_mentions_colgrep_never_reaches_the_classifier` |
| classified stage empty (`bash.`) | `UNKNOWN_STAGE = ""` | `test_a_classified_residue_is_counted_from_its_output_and_is_never_bash_dot` |
| classifier gets no output | `labels.shown` | `test_the_classifier_is_shown_a_truncated_command_and_output` |
| Read ignores `startLine` / uses `totalLines` | `align.read_tool_shown` | `test_a_read_is_the_lines_claude_code_returned_not_an_alignment` (both) |
| result paired with the wrong call | `trace_calls.calls` frame offset | 4 failed: `test_each_call_gets_the_output_of_its_own_result` and 3 more |
| kit event keys or shown keys drift from the battery's | `outcomes.EVENT_KEYS`, `SHOWN_KEYS` | `test_the_event_and_shown_keys_are_the_batterys` (both) |
| `located_file` always true, `file_f1` always perfect, malformed locations cite something | `grade.py` | `test_f1_and_jaccard_weights_and_located`, `test_missing_or_malformed_locations_cite_nothing_and_say_why` |
| `evaluate` skips the cache-variable check | `commands.sh` | `test_a_missing_prerequisite_fails_loudly_before_candler_runs[COLGREP_STUDY_CACHE]` |
| model note not passed to the outcome | `tool_roles.labels` | `test_the_labels_evidence_names_the_resolved_classifier_model` |
| per-call notes read back without the `ref` filter | `outcomes.labels_by_call` | `test_what_labels_outcome_writes_is_what_labels_by_call_reads_back` |
| export parses the model note | `export._label_sources` | `test_the_classifier_model_note_is_not_a_label_note` |
| `treatment_repo` collected | `conftest.py` and `norecursedirs` removed, a failing test planted in the repo | collected once (1 match) without the config, 0 with it (checked by hand: a committed guard would need a planted file) |

### Second pass injections

All fifteen were injected into the committed source (`d4b9408a`) and **caught**; the table says which of the
second verifier's injections the first suite had missed, and what catches each now.

| Injected bug | Missed before | Caught now by |
|---|---|---|
| colgrep check case-sensitive (command, output) | yes (F1) | `test_a_call_that_mentions_colgrep_never_reaches_the_classifier` |
| `unique_line` ignores repeats | yes (F2) | `test_a_repeated_non_blank_line_next_to_an_anchor_is_not_claimed` |
| `located_file` is `cited <= gold` | yes (F3) | `test_a_mixed_citation_of_a_gold_and_a_stray_file_is_located` and `test_f1_and_jaccard_weights_and_located` |
| `hedged` inverted | yes (F4) | `test_the_hedged_count_follows_the_answer` |
| only the first search part counted; a mixed call's chars attributed to search | yes (F5) | `test_two_search_pipelines_are_both_counted_and_a_mixed_call_attributes_nothing_to_search` (each bug fails it) |
| stderr reason not redacted | yes (F6) | `test_the_stderr_reason_passes_through_redact` |
| ranges not split on commas; `L` prefix refused; path not normalised; outside-pool range uncapped; empty list unnamed | yes (F8-F10) | `test_several_ranges_and_an_l_prefix_are_accepted`, `test_paths_are_cleaned_and_one_that_escapes_the_pool_is_no_gold_file`, `test_a_range_on_a_path_outside_the_pool_is_cut_at_the_documented_cap`, `test_missing_or_malformed_locations_cite_nothing_and_say_why` |
| coverage over all lines; coverage counting blank shown lines; WHOLE 0.95 to 0.9 | yes (F12) | `test_extent_is_whole_from_95_percent_of_the_non_blank_lines` (the first also fails five other alignment guards) |

## What is left

The dry run (not started); the sealed runs and `kit-store/`, `kit-state/`, `scratch/cache-v2/` stay until
the coordinator has read this report. The classifier has still never answered a real residue call in a
sealed run (none occurred). The `locations` request has not met a real agent: the dry run will show
whether the six models write the key at all.
