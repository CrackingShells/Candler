"""Export of Candler outcomes to the S5 study dataset: one row per run.

Home of S5 (architecture v1). Two Candler outputs are joined:

* ``candler analyze --evaluator N@V`` JSON record (the default format; ``--table runs`` is CSV
  only): its ``runs`` list holds the run key, the integrity, ``comparable`` (flat dotted keys) and
  ``measured`` (flat dotted keys);
* ``candler inspect <run>`` JSON, one per run: every outcome with value, weight (only when the
  plug-in set one), status, evidence and request id, grouped by expectation, newest request first.
  The first record per (evaluator, expectation) is kept;
* ``<store>/runs/<run>/manifest.json``: ``comparable.treatment.tag`` is the arm, which neither of
  the two commands shows.

Every field path of those two documents lives in the constants and in ``read_runs`` and
``read_outcomes`` below, so that a change found by ``probe_candler`` touches this file in one
place. The shapes are those the probe measured on a real store (probe_candler leaf report,
sections Schema impact and inspect output shape), not inferred. This module never
reads a trace. Derived measures are not exported (``estimators.derive``).

Usage: ``export.py --store S --evaluator reads@0.1.0 --out data.csv`` against a store, or
``export.py --runs-json runs.json --inspect-dir DIR --manifest-dir DIR --out data.csv`` against saved documents.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pandas as pd

HERE = Path(__file__).resolve().parent
DICTIONARY = HERE / "contract" / "dictionary.json"
MAX_INSPECT_PROCESSES = 4
ARMS = ("colgrep-base", "colgrep-with-md-matches")  # control, treatment: the levels of the colgrep factor (the one definition)
MISSING = "NA"
# Candler stores the alias a model was asked by; the dictionary's `model` values are the real names (v2 K4).
# The mapping is rv_models.py's on 2026-12-03 (saved beside the runs); a real name passes through unchanged.
MODEL_ALIASES = {
    "RiVault/Reasoning-Small": "Qwen/Qwen3.8-27B",
    "RiVault/Instruction-Small": "google/gemma-4-26B-A4B-it",
    "RiVault/Agentic-Medium": "deepseek-ai/DeepSeek-V4-Flash",
    "RiVault/Instruction-Medium": "nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B",
    "RiVault/Reasoning-Large": "XiaomiMiMo/MiMo-V2.6-Pro-RL",
}

# Probe: `comparable` holds `model.id` and `prompt.values` (an object `{"question": id}`); the arm is
# in the run's manifest only (`read_arm`).
MODEL_PATH, QUESTION_PATH, ARM_PATH = "model.id", "prompt.values", ("comparable", "treatment", "tag")
# `run.usage` is an object, the others are scalars.
USAGE_FIELDS = {
    "tok_in": "input_tokens",
    "tok_out": "output_tokens",
    "tok_cache_creation": "cache_creation_input_tokens",
    "tok_cache_read": "cache_read_input_tokens",
}
MEASURED_SCALARS = {"turns": "run.num_turns", "wall_ms": "run.duration_ms", "cost_usd": "run.cost_usd"}

# S3 expectation ids, in the one place that names them.
GATES = {"answer_correct": "success.answer_correct", "located_file": "success.located_file"}
HEDGED = "success.hedged"  # descriptive counts {hedged: 0|1}
TERMINATION = "success.termination"  # descriptive counts, one of the four categories is 1
QUALITY = {"file_f1": "success.file_f1", "line_jaccard": "success.line_jaccard"}
EVENTS, SHOWN, SEARCH, LABELS = "reads.events", "reads.shown_chars", "reads.search_calls", "roles.labels"
EVENT_KEYS = [f"{t}.{k}.{e}" for t in ("read_tool", "bash") for k in ("md", "code", "other") for e in ("whole", "partial")]
SHOWN_KEYS = [f"{t}.{k}" for t in ("read", "search", "list") for k in ("md", "code", "other")]
ROLE_SOURCES = ("table", "classifier", "unparsed")
STRATA = {"deep": "deep_md", "shallow": "shallow_md", "code": "code_answer"}
RUN_KEY = re.compile(r"^(?P<cell>[0-9a-f]+)-r(?P<replicate>\d+)-a(?P<attempt>\d+)$")


def column(prefix: str, key: str) -> str:
    """The S5 column of a flattened S3 count key, e.g. `read_tool.md.whole` -> `ev_read_tool_md_whole`."""
    return f"{prefix}_{key.replace('.', '_')}"


def columns() -> list[str]:
    """The S5 column names in order, read from the contract's dictionary (their only home)."""
    return [v["name"] for v in json.loads(DICTIONARY.read_text())["variables"]]


def stratum_of(question: str) -> tuple[str, str]:
    """(stratum, source) from the id `<source>-<depth|code>-<nn>` (S1)."""
    source, depth, _ = question.split("-", 2)
    return STRATA[depth], source


# ---------------------------------------------------------------- the two Candler readers


def candler(*args: str) -> object:
    """Run the candler binary (`CANDLER_BIN`, default `candler`) and parse its JSON output."""
    done = subprocess.run([os.environ.get("CANDLER_BIN", "candler"), *args], capture_output=True, text=True, check=True)
    return json.loads(done.stdout)


def fetch_report(evaluator: str) -> dict:
    """The `analyze` JSON record (the default format). Not given `--experiment`: it refuses a store that holds other experiments."""
    return candler("analyze", "--evaluator", evaluator)  # type: ignore[return-value]


def read_arm(manifest: dict) -> str:
    """The arm of a run: `comparable.treatment.tag` of its `<store>/runs/<run>/manifest.json`."""
    node = manifest
    for part in ARM_PATH:
        node = node[part]
    return node


def fetch_inspect(run_keys: list[str], workers: int = MAX_INSPECT_PROCESSES) -> dict[str, dict]:
    """One `inspect <run>` document per run, in at most `workers` processes."""
    workers = min(workers, MAX_INSPECT_PROCESSES)
    with ThreadPoolExecutor(workers) as pool:
        docs = list(pool.map(lambda key: candler("inspect", key), run_keys))
    return dict(zip(run_keys, docs, strict=True))


def read_runs(report: dict) -> list[dict]:
    """Normalise the `runs` list of an `analyze` record (the `RunRow` shape the probe measured).

    Each row: `run` (key string), `cell`, `integrity` (`{"kind": "valid"|"invalid", ...}`),
    `comparable` and `measured`, both maps from a dotted path to a JSON value.
    """
    rows = []
    for row in report["runs"]:
        parsed = RUN_KEY.match(row["run"])
        if parsed is None:
            raise ValueError(f"run key {row['run']!r} is not <cell>-r<replicate>-a<attempt>")
        rows.append(
            {
                "run": row["run"],
                "replicate": int(parsed["replicate"]),
                "attempt": int(parsed["attempt"]),
                "integrity": "valid" if row["integrity"].get("kind") == "valid" else "invalid",
                "comparable": row["comparable"],
                "measured": row["measured"],
            }
        )
    return rows


def read_outcomes(doc: dict) -> list[dict]:
    """Normalise the `outcomes` list of one `inspect <run>` document (`render_run`, `outcome_of`).

    Each outcome: `evaluator` ("name@version"), `expectation`, `status`, `value`
    (`{"kind": ..., ...}` or None), `weight` (`{"num", "den"}` or None), `evidence` (list of
    `{ref?, note?}`) and `request` (a UUIDv7 string).
    """
    return [
        {
            "evaluator": str(o["evaluator"]),
            "expectation": str(o["expectation"]),
            "status": o["status"],
            "value": o.get("value"),
            "weight": o.get("weight"),
            "evidence": o.get("evidence") or [],
            "request": str(o["request"]),
        }
        for o in doc["outcomes"]
    ]


# ---------------------------------------------------------------- joining


def current_records(outcomes: list[dict]) -> dict[str, dict]:
    """The newest request per (evaluator, expectation), keyed by expectation id.

    The newest request is the one with the largest request id: UUIDv7, time ordered, so the order of
    the list is not relied on (`inspect` happens to list the newest first). An expectation held by
    two evaluators is ambiguous and refused.
    """
    newest: dict[tuple[str, str], dict] = {}
    for o in outcomes:
        key = (o["evaluator"], o["expectation"])
        if key not in newest or o["request"] > newest[key]["request"]:
            newest[key] = o
    by_expectation: dict[str, dict] = {}
    for (evaluator, expectation), o in newest.items():
        if expectation in by_expectation:
            raise ValueError(f"expectation {expectation} is held by {evaluator} and {by_expectation[expectation]['evaluator']}")
        by_expectation[expectation] = o
    return by_expectation


def _gate(record: dict | None) -> object:
    if record is None or record["status"] not in ("pass", "fail"):
        return None
    return int(record["status"] == "pass")


def _hedged(record: dict | None) -> object:
    """`success.hedged` is a descriptive count record, `{hedged: 0 | 1}`; it is missing unless it passed (S3 v2)."""
    if record is None or record["status"] != "pass" or not record["value"]:
        return None
    return int(record["value"]["counts"]["hedged"])


def _termination(record: dict | None) -> object:
    """`success.termination` is a descriptive count record with one category set to 1; its name is the value (S3)."""
    if record is None or record["status"] != "pass" or not record["value"]:
        return None
    return next((k for k, v in record["value"]["counts"].items() if v), None)


def _fraction(record: dict | None) -> object:
    """A quality outcome's `weight.num / weight.den`, never its status (S3)."""
    weight = None if record is None else record["weight"]
    return None if not weight or not weight["den"] else weight["num"] / weight["den"]


def _counts(record: dict | None, keys: list[str], prefix: str) -> dict[str, object]:
    if record is None or record["status"] != "pass" or not record["value"]:
        return {column(prefix, k): None for k in keys}
    held = record["value"]["counts"]
    return {column(prefix, k): int(held.get(k, 0)) for k in keys}


def _label_sources(record: dict | None) -> dict[str, object]:
    if record is None or record["status"] != "pass":
        return {f"rolesrc_{s}": None for s in ROLE_SOURCES}
    seen = [json.loads(e["note"])["src"] for e in record["evidence"] if e.get("ref") and e.get("note")]  # the classifier-model note has no ref
    return {f"rolesrc_{s}": seen.count(s) for s in ROLE_SOURCES}


def _measured(measured: dict) -> dict[str, object]:
    usage = measured.get("run.usage") or {}
    out: dict[str, object] = {name: usage.get(field) for name, field in USAGE_FIELDS.items()}
    out.update({name: measured.get(path) for name, path in MEASURED_SCALARS.items()})
    return out


def to_dataset(runs: list[dict], outcomes_by_run: dict[str, list[dict]], arms: dict[str, str]) -> pd.DataFrame:
    """The S5 dataset: one row per run, only the current record per expectation, columns as `columns()`.

    Every attempt of a run is its own Candler run and `analyze` counts every valid one (a retry only
    follows an invalid first attempt, `runner/exec/mod.rs`; no rule replaces an attempt). The row
    kept per (question, model, arm, replicate) is therefore a valid attempt if there is one, the highest
    attempt among those. A missing outcome is `None` (written `NA`).
    """
    rows: dict[tuple, dict] = {}
    for run in runs:
        found = {
            "question": (run["comparable"].get(QUESTION_PATH) or {}).get("question"),
            "model": MODEL_ALIASES.get(run["comparable"].get(MODEL_PATH), run["comparable"].get(MODEL_PATH)),
            "arm": arms.get(run["run"]),
        }
        if None in found.values():
            raise ValueError(f"run {run['run']}: question, model or arm missing ({found}; comparable keys {sorted(run['comparable'])})")
        stratum, source = stratum_of(found["question"])
        records = current_records(read_outcomes(outcomes_by_run[run["run"]]))
        row = {**found, "replicate": run["replicate"], "stratum": stratum, "source": source, "integrity": run["integrity"]}
        row.update({name: _gate(records.get(expectation)) for name, expectation in GATES.items()})
        row.update({name: _fraction(records.get(expectation)) for name, expectation in QUALITY.items()})
        row["hedged"] = _hedged(records.get(HEDGED))
        row["termination"] = _termination(records.get(TERMINATION))
        row.update(_counts(records.get(EVENTS), EVENT_KEYS, "ev"))
        row.update(_counts(records.get(SHOWN), SHOWN_KEYS, "chars"))
        searches = records.get(SEARCH)
        row["search_calls"] = None if searches is None or not searches["value"] else sum(searches["value"]["counts"].values())
        row.update(_label_sources(records.get(LABELS)))
        row.update(_measured(run["measured"]))
        key = (found["question"], found["model"], found["arm"], run["replicate"])
        rank = (run["integrity"] == "valid", run["attempt"])
        if key not in rows or rank > rows[key]["rank"]:
            rows[key] = {"rank": rank, "row": row}
    frame = pd.DataFrame([r["row"] for r in rows.values()], columns=columns())
    return frame.sort_values(["question", "model", "arm", "replicate"], ignore_index=True)


def write_csv(frame: pd.DataFrame, path: Path) -> None:
    """Write `frame` as the dataset's CSV: whole numbers as integers, a missing cell as `NA`."""
    out = frame.copy()
    for name in out.columns:
        if pd.api.types.is_float_dtype(out[name]) and out[name].dropna().map(float.is_integer).all() and name not in ("file_f1", "line_jaccard", "cost_usd"):
            out[name] = out[name].astype("Int64")
    out.to_csv(path, index=False, na_rep=MISSING)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--out", type=Path, required=True)
    live = parser.add_argument_group("from a store")
    live.add_argument("--store", type=Path, help="the store root, for <store>/runs/<run>/manifest.json")
    live.add_argument("--evaluator")
    saved = parser.add_argument_group("from saved documents")
    saved.add_argument("--runs-json", type=Path, help="an `analyze` JSON record")
    saved.add_argument("--inspect-dir", type=Path, help="a directory of <run key>.json `inspect` documents")
    saved.add_argument("--manifest-dir", type=Path, help="a directory of <run key>.json run manifests")
    args = parser.parse_args(argv)
    if args.runs_json:
        runs = read_runs(json.loads(args.runs_json.read_text()))
        docs = {r["run"]: json.loads((args.inspect_dir / f"{r['run']}.json").read_text()) for r in runs}
        manifests = {r["run"]: json.loads((args.manifest_dir / f"{r['run']}.json").read_text()) for r in runs}
    else:
        runs = read_runs(fetch_report(args.evaluator))
        docs = fetch_inspect([r["run"] for r in runs])
        manifests = {r["run"]: json.loads((args.store / "runs" / r["run"] / "manifest.json").read_text()) for r in runs}
    write_csv(to_dataset(runs, docs, {k: read_arm(v) for k, v in manifests.items()}), args.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
