# container_guards: review v0

**Verdict:** PASS, one pass by `spec-verifier` (Sonnet) on `test/plugin-evaluator-only-guards` at 50b75bf4; one cosmetic fix (the live guard's Bite wording) went back to the implementer and landed as d717e83c after the rebase.

## Coordinator go applied at Step 1
Resolver route: the production `Resolver` over `FileValues::new(file.fixed()).relative_to(dir)`, inline in the guard, with no preflight step and nothing of the plug-in setup copied. The extension must be built in the run. The I8 positive control reads `servers` `nested/deep/b.txt`.

## What the verifier attacked
| Target | Result |
|:--|:--|
| I8 Bite, clause 3 (ground truth disabled, canary copied into `servers`) | red at `i8_e2e.rs:191`, "the start seeker found files: seeker:start:file:/work/srv/copy.txt"; reverted, green in 106.6 s |
| Live guard Bite, inputs not mounted | red at `mcp_tools_e2e.rs:507`, "python: can't open file '/work/env/client.py'"; reverted, green in 2.0 s |
| Extension built in this run | the image id must be listed now and absent from the list taken at the test's start |
| I8 positive control unique | the seeker must report exactly one control file, ending in `/nested/deep/b.txt` |
| Accretion | none; `resolved_path` is the one new helper, `seam.rs` reused |
| Leftovers | none; `git grep i8-env -- crates` empty |
| Scope | seven files, all the leaf's own |
| Doc comments | `Guards: / Oracle: / Bite:` on both, describing the experiment path |
| Clippy | clean |
| Docker | image and container lists unchanged after the runs |

## Merge
The coordinator replaced `plugin_environment_serves_live_mcp_tools` with `experiment_environment_serves_live_mcp_tools` in `.github/workflows/container-e2e.yml` in the merge commit.
