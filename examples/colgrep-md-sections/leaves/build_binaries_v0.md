# build_binaries v0: both colgrep arms, built and indexed

All counts below are on the PROVISIONAL pool (`paper/` = the `*.md` of the papers dir, `report/` =
Candler `__reports__ __design__` at df2fbd27, `code/` = colgrep-mcp at cbc51b1; 588 files indexed).
They must be re-read when `corpus_questions` merges the real pool (same source rules, so they should match).
`kit/binaries.json` carries the same numbers, marked `"pool": "provisional"`. ONNX Runtime provenance is its shared `onnxruntime` block.

## Builds

| Arm | Source commit | `--version` in linux/arm64 | sha256 | Build |
|---|---|---|---|---|
| `colgrep-base` | c6c091d7ee14 (lightonai, 1.8.5) | `1.8.5` | b2dc9fa670e5a555530c3e0b13d4d2cad6f7413be6027e7e277ba38d903f8e13 | 164 s cold |
| `colgrep-with-md-matches` | 7f1e85582112 (CrackingShells `install/markdown-sections`) | `1.8.5+cs.1` | 59dc09118980aaa026cb87168f4cb0dddd7342ccbafdc2f537491276d814b55c | 71 s, cargo cache warm |

Recipe: `kit/treatment/docker/build.Dockerfile` (`rust:1-bookworm`, rustc 1.100.1, apt `libssl-dev
pkg-config cmake`, `cargo build --release --locked -p colgrep`, default features: this is the upstream
release recipe for `aarch64-unknown-linux-gnu`, `.github/workflows/release.yml`). No `rust-toolchain.toml`
exists upstream, so the toolchain is current stable. `CARGO_BUILD_JOBS=4`. Sources via `git archive`; the
next-plaid checkout was only read (still on `main`, clean). The two source trees differ only in the
version string, `parser/markdown.rs`, `parser/mod.rs`, `parser/text.rs`, the parser tests and READMEs.
Binaries are 148 MB each, so git-ignored and pinned by hash. Debian `stable-slim` runs them as is
(dynamic libssl and libstdc++ are present).

Arm identity: `binaries.json` records each arm's `git archive` tree id (base 758d5d94..., fork 706b20da...).
Both builds share the BuildKit target cache, a residual risk that one arm's artifacts leak into the other.
Two independent differences close it: the arms differ by `--version` (`1.8.5` vs `1.8.5+cs.1`) and by unit type
(`markdown/document` vs `markdown/section`), and the swap bite fails on both.

Deviation from the leaf text: Docker's `RUN --mount=type=cache` is a BuildKit cache, not a `docker volume`.
Its ids are `colgrep-study-cargo-{registry,git,target}` (1.19 GB, ~0 and 1.86 GB). Remove them with
`docker builder prune --filter id=<id>`-style filters by name; do not run a bare prune.

## Units

Source of counts: `index/metadata.db` (table `METADATA`) of each index. No subcommand lists units by
kind: `colgrep status` prints only project, model and index path.

| Arm | md units | kind | code and other units | total |
|---|---|---|---|---|
| base | 403 | `markdown/document` (1 per file) | 1119 | 1522 |
| fork | 4206 | `markdown/section` | 1119 | 5325 |

The code units are identical: per (language, unit_type) every row matches (python function 592, rawcode
177, constant 134, class 42, method 34; text document 49; json 34; shell function 27, rawcode 13; toml 11;
yaml 6). So the only difference is the 403 md files becoming 4206 sections (10.4 per file). Markdown files
are the same 403 in both arms. Section headings carry a parent chain in `qualified_name` (`file::H1::H2`).

Observation for the kit and battery: the fork's `--json` output gives section hits an inflated span, while
the db and the text output carry the true one (verifier's measures). `architecture.md` "Contracts &
Invariants": `--json` 1-1876, db 1570-1570. colgrep_mcp `00-architecture_v0.md`: `--json` 88-239, db 88-88.
So `end_line` is inflated (toward the file end or the next sections) and `line` can be 1. If the
colgrep-mcp server or any grader reads line spans from `--json`, section hits look wider than they are.
Not a schema change by itself; re-check where the study reads line ranges.

## Index location (risk P7)

- Default: `$HOME/.local/share/colgrep/indices/<project_name>-<8 hex>/` (`XDG_DATA_HOME` is honoured;
  macOS uses Application Support otherwise). Hash = xxh3_64 of `<absolute project path>|<model id>`.
  Here `/pool` gives `pool-3ed91006`. The index is found only if the project sits at the same absolute
  path as when indexed.
- Override: env var `COLGREP_DATA_DIR` sets the index root directly (no flag exists). `config.json` is
  read from its PARENT directory, so use `/x/indices`, never `/idx`.
- Read-only does NOT work: on a read-only mount `search` fails creating `.lock`, and `search --no-update`
  still fails opening `index/merged_codes.lock`. The index dir must be writable.
- What works (tested, `--read-only` root, tmpfs HOME and /tmp, pool and prebuilt index mounted read-only):
  copy the baked index into the writable data dir at start. 31 ms (base, 27.6 MB) and 64 ms (fork, 56.4
  MB). The first search then costs 250-280 ms and does not re-index (the file hashes are unchanged).
  Equivalent: bake the index into the image at the default HOME path of a writable layer.
- Also needed at run time, found by running: an ONNX Runtime `libonnxruntime.so` 1.23.0 for aarch64 via
  `ORT_DYLIB_PATH` (the upstream download URL 404s, D16), the encoder files under
  `HF_HOME/hub` (below), and `ca-certificates` only if anything downloads.
- Encoder `lightonai/LateOn-Code-edge`, revision 4bcdf5ed93f791259eb130b577a240f753d68dd8; sha256 in
  `binaries.json` per file (`model.onnx` ac5a92a6..., `model_int8.onnx` eac35bda..., `tokenizer.json` a388b949...).

Index cost over the provisional pool (docker run wall time, model and ORT cached): base 42 s, fork 95 s
(2.3x); size 27.6 MB vs 56.4 MB (2.0x). One run each; not repeated.

## Bites

| Injected fault | Check | Result |
|---|---|---|
| the two binaries swapped in a scratch copy | version + sha256 against `binaries.json` | both arms FAIL (`want=1.8.5 got=1.8.5+cs.1` and the reverse) |
| the md/code unit counts of the two arms swapped in a scratch copy of `binaries.json` | the Step 2 assertion `fork md > base md` | AssertionError, then PASS on the real file |

## Footprint

- Wall time: builds 164 s + 71 s; indexes 42 s + 95 s; model download once (103 MB incl. ORT 18.5 MB).
- Memory: builds ran at `CARGO_BUILD_JOBS=4` inside Docker's 16 GB; no OOM.
- Disk still held: `kit/treatment/docker/{base,md}/colgrep` 296 MB (git-ignored); BuildKit cache ~3.0 GB;
  volume `colgrep-study-hf` 103 MB; image `colgrep-study-runner` 146 MB (+ pulled `debian:stable-slim`);
  scratch dir `<study-dir>/scratch/build_binaries/` 90 MB after cleanup (895 MB before
  the source trees and binary copies were removed).
- Host: `colgrep --version` = `1.8.5+cs.1`; `~/.cargo/bin`, `registry`, `.crates*.toml` unchanged;
  `~/.cargo/.global-cache` was touched at 14:18, not by this leaf (Docker builds, no host mount); no `target/` in the next-plaid checkout.
  `docker ps -a --filter name=colgrep-study` lists nothing.

## Reused

Nothing to reuse from Candler's evaluator or the diet audit: this leaf is binary building. Used the
upstream release recipe (`release.yml`, README feature table), Docker BuildKit cache mounts, the
`sqlite3` of the standard library to read `metadata.db` (no new helper script is committed).

## Verifier

Left to the coordinator.
