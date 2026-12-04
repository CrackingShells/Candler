"""One home each for the names the kit, the suite and the battery share. The battery is its own uv project and cannot
import the kit, so its copies are read from its source and compared here."""

import ast
import json
import sys
import tomllib
from pathlib import Path

from colgrep_study import outcomes

KIT = Path(__file__).resolve().parents[2]
BATTERY = KIT.parent / "battery"
sys.path.insert(0, str(KIT))
import make_experiment  # noqa: E402


def battery_constants(*names: str) -> dict:
    """The module-level constants of battery/export.py, evaluated from their own assignments (no import: it needs pandas)."""
    env: dict = {}
    for node in ast.parse((BATTERY / "export.py").read_text()).body:
        if not isinstance(node, ast.Assign):
            continue
        target = node.targets[0]
        ids = [t.id for t in target.elts] if isinstance(target, ast.Tuple) else [target.id] if isinstance(target, ast.Name) else []
        if set(ids) & set(names):
            value = eval(compile(ast.Expression(node.value), "export.py", "eval"), {}, dict(env))  # noqa: S307
            env.update(zip(ids, value, strict=True) if isinstance(target, ast.Tuple) else [(ids[0], value)])
    return env


def test_the_event_and_shown_keys_are_the_batterys():
    held = battery_constants("EVENT_KEYS", "SHOWN_KEYS")
    assert held["EVENT_KEYS"] == outcomes.EVENT_KEYS and held["SHOWN_KEYS"] == outcomes.SHOWN_KEYS


def test_the_arms_and_the_model_aliases_are_the_batterys():
    held = battery_constants("ARMS", "MODEL_ALIASES")
    assert tuple(held["ARMS"]) == make_experiment.ARMS
    assert list(held["MODEL_ALIASES"]) == make_experiment.MODELS
    dictionary = json.loads((BATTERY / "contract" / "dictionary.json").read_text())["variables"]
    by_name = {v["name"]: v for v in dictionary}
    assert list(held["MODEL_ALIASES"].values()) == by_name["model"]["allowed_values"]
    assert list(held["ARMS"]) == by_name["arm"]["allowed_values"]
    commands = (KIT / "commands.sh").read_text()
    assert all(arm in commands for arm in make_experiment.ARMS)


def test_the_s3_ids_of_the_suite_are_the_ones_the_export_reads():
    held = battery_constants("GATES", "QUALITY", "HEDGED", "TERMINATION", "EVENTS", "SHOWN", "SEARCH", "LABELS")
    wanted = {*held["GATES"].values(), *held["QUALITY"].values(), held["HEDGED"], held["TERMINATION"], held["EVENTS"], held["SHOWN"], held["SEARCH"], held["LABELS"]}
    suite = {e["id"] for e in tomllib.loads((KIT / "suite.toml").read_text())["expectations"]}
    assert suite == wanted


def test_the_dry_experiment_differs_from_the_full_one_only_in_its_levels_and_replicates():
    full, dry = make_experiment.experiment(), make_experiment.dry(make_experiment.experiment())
    assert {k: v for k, v in dry.items() if k not in ("replicates", "factors")} == {k: v for k, v in full.items() if k not in ("replicates", "factors")}
    assert [f["path"] for f in dry["factors"]] == [f["path"] for f in full["factors"]]
    levels = {f["path"]: f["levels"] for f in dry["factors"]}
    assert levels["model.id"] == [m for m in make_experiment.MODELS if m in make_experiment.DRY_MODELS]
    assert [lv["question"] for lv in levels["prompt.values"]] == [q for q in make_experiment.DRY_QUESTIONS]
    assert levels["request.treatment"] == next(f for f in full["factors"] if f["path"] == "request.treatment")["levels"]
    strata = {q["id"]: q["stratum"] for q in tomllib.loads((KIT / "questions.toml").read_text())["question"]}
    assert {strata[q] for q in make_experiment.DRY_QUESTIONS} == {"deep_md", "shallow_md", "code_answer"}
    assert make_experiment.OUT_DRY.read_text() == make_experiment.tomli_w.dumps(dry, multiline_strings=True)
