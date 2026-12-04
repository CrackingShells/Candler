# /// script
# requires-python = ">=3.12"
# dependencies = ["tomli-w==1.2.0"]
# ///
"""Write kit/experiment.toml from the files that own its parts, so no part has a second copy.

* the 24 prompts and ids come from questions.toml (`prompt_levels`);
* the colgrep hooks come from hooks/hook.json, as `colgrep --install-claude-code --hook-mode
  colgrep` wrote them, and the cache hook from cache/experiment.fragment.toml; both go into the one
  `hooks.claude-code` table (v2 K1);
* the arms are the two tags of the treatment repository and nothing else.

`uv run kit/make_experiment.py` rewrites experiment.toml; `--check` fails when it is stale. `--sealed`
writes experiment_sealed.toml instead: the same file cut to one model, one question and one replicate,
for the first sealed run of each arm (it is git-ignored). `--dry` writes experiment.dry.toml: the same file
with only the factor levels and the replicates narrowed (the dry slice of the leaf `dry_run`).
"""
from __future__ import annotations

import argparse
import json
import sys
import tomllib
from pathlib import Path

import tomli_w

HERE = Path(__file__).resolve().parent
OUT = HERE / "experiment.toml"
OUT_DRY = HERE / "experiment.dry.toml"
MODELS = [  # alias -> real name, as rv_models.py reports it (K4)
    "RiVault/Reasoning-Small",  # Qwen/Qwen3.8-27B
    "RiVault/Instruction-Small",  # google/gemma-4-26B-A4B-it
    "RiVault/Agentic-Medium",  # deepseek-ai/DeepSeek-V4-Flash
    "RiVault/Instruction-Medium",  # nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B
    "RiVault/Reasoning-Large",  # XiaomiMiMo/MiMo-V2.6-Pro-RL
]
ARMS = ("colgrep-base", "colgrep-with-md-matches")
# Caps. The turn cap stays at 40 (Eliott, 2026-12-03): a capped run is a measured outcome, categorised by `reads` (termination), not
# a defect to size away; leaves/dry_run_v0.md §Budget has the turn distribution that a cap of 150 gave. `JOB_WALL_S` bounds the whole
# job: 1,440 runs, 7.6 to 8.8 h expected and 13.8 to 15.9 h worst case at 4 in parallel (dry_run_v0.md line 14), so 16 h.
TURN_CAP = 40
PER_RUN_WALL_S = 900
JOB_WALL_S = 57600  # 1,440 runs: leaves/dry_run_v0.md §Budget, worst case 13.8 to 15.9 h at 4 in parallel
# K3: the answer sentence is part of the instrument (the S1 rule grades the first stated value) and asks for
# the cited locations the approved plan grades `located_file`, `file_f1` and `line_jaccard` from.
TEMPLATE = (
    "{text}\n\n"
    "The documents are the files under /srv/corpus. Find the answer in them. Then create /work/outputs with "
    'mkdir -p and write a JSON object to /work/outputs/answer.json with two keys. The key "answer" holds the '
    "answer alone, with its unit if it has one, and nothing else. The key \"locations\" holds a list with one entry "
    'for each place in the documents that states the answer: an object with the key "path" (the file, as it is '
    'under /srv/corpus) and the key "lines" (the first and last line of the passage, like "40-46"). '
    "Reply with the single word done. This is a non-interactive run: proceed without asking for confirmation."
)


def prompt_levels(questions: Path = HERE / "questions.toml") -> list[dict[str, str]]:
    """One level per question: its id (the join key) and the prompt text, both from questions.toml."""
    return [{"question": q["id"], "text": q["prompt"]} for q in tomllib.loads(questions.read_text())["question"]]


def hooks() -> dict:
    """The merged `hooks.claude-code` table: colgrep's hooks, then the cache hook, per event."""
    settings = json.loads((HERE / "hooks" / "hook.json").read_text())["hooks"]
    cache = tomllib.loads((HERE / "cache" / "experiment.fragment.toml").read_text())["fixed"]["hooks"]["claude-code"]
    for event, entries in cache["settings"].items():
        settings[event] = [*settings.get(event, []), *entries]
    return {"settings": settings, "files": cache["files"]}


def experiment() -> dict:
    return {
        "schema": "experiment/1",
        "replicates": 3,
        "secrets": ["RIVAULT_LLM_INFERENCE"],
        "fixed": {
            "permission_mode": "bypassPermissions",
            "model.endpoint": "https://<llm-endpoint>",
            "model.token_secret": "RIVAULT_LLM_INFERENCE",
            "isolation.build.dockerfile": "treatment/docker/Dockerfile",
            "isolation.build.context": "treatment:docker",
            "prompt.template": TEMPLATE,
            "hooks": {"claude-code": hooks()},
        },
        "factors": [
            {"path": "model.id", "levels": MODELS},
            {"path": "prompt.values", "levels": prompt_levels()},
            {
                "path": "request.treatment",
                "levels": [{"name": "colgrep-study", "tag": arm, "source": "treatment_repo"} for arm in ARMS],
            },
        ],
        "budget": {"per_run": {"wall_s": PER_RUN_WALL_S, "turns": TURN_CAP}, "wall_s": JOB_WALL_S, "max_parallel": 4},
        "harness": {"name": "claude-code"},
        "inputs": [
            {"kind": kind, "path": path, "audience": "evaluators"}
            for kind, path in (("questions", "questions.toml"), ("manifest", "pool/manifest.json"), ("lines", "pool/lines.sqlite"))
        ],
    }


def sealed(full: dict, model: str = MODELS[1], question: str = "paper-deep-05") -> dict:
    """The experiment cut to one cell per arm: the same cells, so the same runs, as the full file."""
    cut = {**full, "replicates": 1}
    cut["factors"] = [
        {**f, "levels": [lv for lv in f["levels"] if lv == model or (isinstance(lv, dict) and lv.get("question") == question) or f["path"] == "request.treatment"]}
        for f in full["factors"]
    ]
    return cut


# The dry slice: the two models that completed the probe loops fastest (probe_candler: DeepSeek-V4-Flash 2.8 s,
# Qwen3.8-27B 3.0 s), one question per stratum, 2 replicates (so every cell has a pair for the cache check and
# the per-question spread). Nothing else differs from the full file.
DRY_MODELS = ("RiVault/Agentic-Medium", "RiVault/Reasoning-Small")
DRY_QUESTIONS = ("paper-deep-05", "report-shallow-01", "code-code-01")  # deep_md, shallow_md, code_answer
DRY_REPLICATES = 2


def dry(full: dict) -> dict:
    """The experiment with its factor levels and replicates narrowed and nothing else changed."""
    keep = {"model.id": lambda lv: lv in DRY_MODELS, "prompt.values": lambda lv: lv["question"] in DRY_QUESTIONS}
    return {
        **full,
        "replicates": DRY_REPLICATES,
        "factors": [{**f, "levels": [lv for lv in f["levels"] if keep.get(f["path"], lambda _: True)(lv)]} for f in full["factors"]],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--sealed", action="store_true", help="write experiment_sealed.toml: one model, one question, one replicate")
    parser.add_argument("--check", action="store_true", help="exit 1 when experiment.toml differs")
    parser.add_argument("--dry", action="store_true", help="write experiment.dry.toml: 2 models, 3 questions, 2 replicates")
    args = parser.parse_args(argv)
    if args.dry:
        text = tomli_w.dumps(dry(experiment()), multiline_strings=True)
        if args.check:
            return 0 if OUT_DRY.read_text() == text else 1
        OUT_DRY.write_text(text)
        return 0
    if args.sealed:
        (HERE / "experiment_sealed.toml").write_text(tomli_w.dumps(sealed(experiment()), multiline_strings=True))
        return 0
    text = tomli_w.dumps(experiment(), multiline_strings=True)
    if args.check:
        return 0 if OUT.read_text() == text else 1
    OUT.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
