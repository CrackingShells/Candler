# Leaf report: probe_cache (v0)

**Verdict: a control passes.** The `SessionStart` nonce hook defeats the RiVault cache inside Claude Code and
is the only control that can reach Claude Code's requests. The `no-cache` body field also passes on the raw
endpoint but Claude Code cannot be made to send it. No `[env]` name is needed.

Model: `RiVault/Instruction-Small` -> `google/gemma-4-26B-A4B-it` (LiteLLM 1.104.1, `hosted_vllm/`).
Route: `/v1/messages`; key from the variable `RIVAULT_LLM_INFERENCE`, never printed. One request in flight.
Raw probes 2026-12-03 with `curl`; Claude Code probes with the host `claude` 2.1.316 (the Candler image pins
2.1.311; see §Choice, dry run).

## Without control

Same body twice (temperature 1.0, 37 input tokens, a seed in the user text so the first send is a miss).
The proxy exposes no cache header (no `x-litellm-cache-key`, no `age`); the evidence is the response id,
the text and `x-litellm-response-duration-ms`.

| Probe | Send 1 | Send 2 | Reading |
|---|---|---|---|
| `/v1/messages`, raw body | id `chatcmpl-9ad19d9dd4300880`, "Bright blue wings soar very high.", 101.2 ms | same id, same text, 10.7 ms | **hit** (copy; the call-id header differs per call) |
| `/v1/chat/completions` (OpenAI route) | `chatcmpl-b79379b3346e9522`, 90.2 ms | same id, same text, 10.1 ms | hit: the route does not matter |
| Claude Code `claude -p`, same prompt, 3 sessions, no hook | `msg_5191c20c-6628-4273-a11a-6e9608899b4a` | the same id and text in sessions 2 and 3 | **hit**: Claude Code's request body is byte-identical across sessions, so replicates of a cell are copies |

The last row is the failing state that matters: two fresh Claude Code sessions with the same prompt got the
same message id and text. The failing state is real for the study, not only for hand-made bodies.

## Controls

| # | Control | Id 1 / id 2 | Text 1 / text 2 | Duration 1 / 2 | Verdict | Reachable from Claude Code |
|---|---|---|---|---|---|---|
| 1 | body `"cache": {"no-cache": true}` | `chatcmpl-a0cd3a29de883573` / `chatcmpl-b8b3e3a52527dc56` | both "Silver scales shimmer under blue waves." | 98.1 / 82.9 ms | **miss** (ids differ, both slow). The same text is a temperature-1 coincidence over 8 tokens; the id is the discriminator. Send 2 reports `cache_read_input_tokens: 32`, which is vLLM's prefix cache, not the response cache | **no**: Claude Code has no setting that adds a body field, and whether the Candler gateway forwards the body unchanged was not verified in its code |
| 2 | header `Cache-Control: no-cache` | `chatcmpl-9f9ea7d9b93dd462` both | both "Ancient roots hold the earth steady." | 95.1 / 10.4 ms | **hit**: the header is ignored | moot (`ANTHROPIC_CUSTOM_HEADERS` is not a reserved name, but the header does nothing) |
| 3 | nonce in the system text (`run-nonce: 1111` vs `2222`) | `chatcmpl-8b9c0962e28ba70c` / `chatcmpl-be9c1834087522c3` | "...through green valleys." / "...through deep canyons." | 97.2 / 95.2 ms | **miss** (ids and texts differ). A nonce that repeats is a hit (row 1 above), so it must be per run | **yes**, as a `SessionStart` hook |
| 3b | the same nonce, from Claude Code's `SessionStart` hook, 2 sessions | `msg_d157da80-e11e-4c24-a731-3379ac04cd9e` / `msg_c2aa7591-3186-4393-89dd-66284f6ef8f4`; again `msg_9b564503-de9c-4ba6-98ca-69d587cdcbf5` / `msg_34dc204b-08de-4f1b-b89e-705d2b96fa71` | differ in the first pair, equal in the second (coincidence; ids differ) | - | **miss** twice | yes |

Non-cache failures: none (no 429, no 5xx). Spend: 10 raw requests and 7 Claude Code sessions of a few
hundred tokens each on a 4B-active model; well below the $1.5 estimate.

## Choice

**The `SessionStart` nonce hook**, the third control and the only one Claude Code can carry. File:
`kit/cache/experiment.fragment.toml`, to be merged by the kit into `[fixed]` of the experiment file, the same
text in both arms (arms differ only by the colgrep binary):

```toml
[fixed.hooks.claude-code.settings]
SessionStart = [{ hooks = [{ type = "command", command = "sh .claude/hooks/cache_nonce.sh" }] }]

[fixed.hooks.claude-code.files]
"cache_nonce.sh" = '''...the script in the fragment, 5 lines...'''
```

The script reads 16 bytes of `/dev/urandom` and prints
`{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"run-nonce: <32 hex>"}}`.
The fragment holds the only copy of the script (TOML cannot reference a file); `tomllib` parses it and the
extracted text ran under Claude Code 2.1.316 as in 3b.

How Candler delivers it (read in `crates/candler-harness-claude-code/src/prepare.rs` and
`crates/candler-schemas/src/agent_config.rs`): `hooks.claude-code.settings` goes verbatim under `hooks` of
`.claude/settings.json`; each `files` entry is written under `.claude/hooks/` and made executable. The command
is written `sh .claude/hooks/...` so the hook needs no exec bit.
Candler's three observation hooks are installed separately through `--settings`, so they do not collide.

Why not the others:
- Control 1 would need Claude Code to add a body field. Candler's `[env]` refuses `ANTHROPIC_BASE_URL`,
  `ANTHROPIC_AUTH_TOKEN` and `ANTHROPIC_API_KEY` (`GATEWAY_RESERVED`, `experiment.env_reserved`), which also
  rules out pointing Claude Code at a proxy that injects the field. Only a change to the gateway sidecar would
  carry it; that is a Candler change, outside this study.
- Control 2 does nothing.
- No `[env]` name is used by the chosen control, so no reserved name is involved.

What it changes in the request: one `SessionStart` additional-context block of about 20 tokens in the first
user turn, in both arms. It is a constant offset, not an arm difference. The nonce also appears in the trace's
`context_start`.

Caveats for the kit and the battery:
- The nonce is per session. Replicates of a cell are independent requests only because each replicate is its
  own Claude Code session; a resumed session would repeat its nonce.
- Within one run every request carries the same nonce but differs in conversation, so no cache hit arises there.
- `hooks` is one table in `[fixed]`: if the kit adds other Claude Code hooks, merge them into the same
  `settings` and `files` tables (a second `hooks.claude-code` table is `experiment.path_overlap`).

### What the dry run must check

1. The experiment validates with the fragment in `[fixed]` (`experiment.cell_value_invalid` would name a bad hook).
2. In the run's `hooks` stream a `SessionStart` entry for `cache_nonce.sh` exists beside Candler's three hooks,
   and exits 0 (the image must hold `sh`, `head`, `od`, `tr`).
3. Two replicates of one cell show different `run-nonce:` values in `context_start`, and different response ids
   in the gateway record of the first request.
4. Both arms show the same hook text and the same digest of the `files` entry.
5. Candler's Claude Code is 2.1.311, not the 2.1.316 used here; the hook output shape
   (`hookSpecificOutput.additionalContext`) was not checked against 2.1.311, so step 3 is the real test.

## Reused

Nothing to reuse: no existing probe of the cache exists beyond the inventory note G4 (`no-cache` body field),
which this report confirms and extends (it is unreachable from Claude Code). The RiVault skill scripts were run
only for the base URL, the variable name and the model table; requests are plain `curl`.

## Footprint

Under 1 s per request; 2 KB of scratch outside the repo, removed at the end. The branch adds two files
(this report and `kit/cache/experiment.fragment.toml`) and dogfood entries D13..3.
