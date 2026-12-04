"""Guards of the classifier wrapper and of what reaches it."""

import os
import sys
from pathlib import Path
from types import SimpleNamespace

import pytest
from conftest import FIX_DIR, make_call, stub_ask

from colgrep_study import labels, outcomes

PLUGIN = Path(__file__).resolve().parents[2] / "plugins" / "tool_roles"


def test_an_answer_is_cached_and_replayed_without_asking_again():
    asked = []
    first = labels.classify_residue("python3 x.py", "out", ask=lambda c, o: asked.append(c) or ("read", "m1"))
    again = labels.classify_residue("python3 x.py", "out", ask=lambda c, o: asked.append(c) or ("list", "m2"))
    assert first == again and first[0] == "read" and first[2] == "m1" and asked == ["python3 x.py"]


def test_the_cache_key_depends_on_the_command_the_output_and_the_wording(monkeypatch):
    answers = {"python3 a.py": ("read", "m"), "python3 b.py": ("list", "m")}
    got = {c: labels.classify_residue(c, "", ask=lambda c, o: answers[c])[0] for c in answers}
    assert got == {"python3 a.py": "read", "python3 b.py": "list"}
    assert labels.cache_key("x", "one") != labels.cache_key("x", "two")
    before = labels.cache_key("x")
    monkeypatch.setattr(labels, "WORDING_VERSION", "roles-next")
    assert labels.cache_key("x") != before


def test_a_failure_or_an_unknown_label_is_none_and_leaves_no_cache_file():
    def down(command, output):
        raise ConnectionError("unreachable")

    assert labels.classify_residue("python3 x.py", ask=down)[0] is None
    assert labels.classify_residue("python3 y.py", ask=lambda c, o: ("banana", "m"))[0] is None
    assert not list(labels.cache_dir().glob("*.json"))


def test_the_semaphore_holds_four_slots_across_holders():
    cache = labels.cache_dir()
    with labels.slot(cache), labels.slot(cache), labels.slot(cache), labels.slot(cache):
        with pytest.raises(TimeoutError):
            with labels.slot(cache, wait_s=0.5):
                pass
    with labels.slot(cache, wait_s=0.5):  # released on exit
        assert os.path.isdir(cache / "slots")


def test_the_classifier_is_shown_a_truncated_command_and_output():
    seen = []
    labels.classify_residue("c" * 5000, "o" * 5000, ask=lambda c, o: seen.append((len(c), len(o))) or ("read", "m"))
    assert labels.shown("c" * 5000, "o" * 5000) == ("c" * labels.COMMAND_CHARS, "o" * labels.OUTPUT_CHARS)


def test_the_classifiers_role_is_the_role_of_the_call():
    c = make_call("Bash", {"command": "python3 x.py"}, "text")
    (n,) = outcomes.label_notes([c], ask=lambda command, output: ("search", "stub-model"))
    assert (n["role"], n["src"], n["stage"], n["model"]) == ("search", "classifier", "unknown", "stub-model")
    assert n["parts"] == [{"role": "search", "stage": "unknown", "argv": ["python3", "x.py"]}]


def test_a_call_that_mentions_colgrep_never_reaches_the_classifier():
    def refuse(command, output):
        assert "colgrep" not in command.lower() and "colgrep" not in output.lower(), "the classifier was shown colgrep"
        return "read", "m"

    by_command = make_call("Bash", {"command": "python3 -c \"import subprocess; subprocess.run(['colgrep','x'])\""}, "hits", seq=1)
    by_output = make_call("Bash", {"command": "python3 run.py"}, "/srv/corpus/a.md:1-9  heading\n(colgrep 1.8.5)", seq=2)
    capital_command = make_call("Bash", {"command": "COLGREP_BYPASS=1 python3 run.py"}, "hits", seq=3)
    capital_output = make_call("Bash", {"command": "python3 run.py"}, "a.md:1-9  heading\nColgrep 1.8.5", seq=4)
    for call in (by_command, by_output, capital_command, capital_output):
        (n,) = outcomes.label_notes([call], ask=refuse)
        assert (n["role"], n["src"], n["stage"]) == ("search", "table", "colgrep.query")


def test_roles_labels_passes_and_labels_unparsed_when_the_classifier_raises():
    def down(command, output):
        raise ConnectionError("unreachable")

    c = make_call("Bash", {"command": "python3 x.py"}, "text")
    (n,) = outcomes.label_notes([c], ask=down)
    assert (n["role"], n["src"]) == ("unparsed", "unparsed")
    out = outcomes.labels_outcome([n])
    assert out["status"] == "pass" and out["value"]["counts"]["unparsed"] == 1


def test_the_plugin_kind_passes_with_the_classifier_down(monkeypatch):
    sys.path.insert(0, str(PLUGIN))
    import tool_roles

    def down(command, output):
        raise ConnectionError("unreachable")

    monkeypatch.setattr(labels, "ask_rivault", down)
    ctx = SimpleNamespace(trace=SimpleNamespace(abs=FIX_DIR / "trace.jsonl"), raw=[{"stream": "stdout", "path": str(FIX_DIR / "stdout.jsonl.gz")}])
    out = tool_roles.labels({}, ctx, [])
    assert out["status"] == "pass" and sum(out["value"]["counts"].values()) == 3 and out["value"]["counts"]["search"] == 1


def test_roles_labels_passes_and_labels_unparsed_without_a_cache_directory(monkeypatch):
    monkeypatch.delenv("COLGREP_STUDY_CACHE")
    (n,) = outcomes.label_notes([make_call("Bash", {"command": "python3 x.py"}, "text")], ask=stub_ask)
    assert (n["role"], n["src"]) == ("unparsed", "unparsed")


def test_the_labels_evidence_names_the_resolved_classifier_model(monkeypatch):
    monkeypatch.setattr(labels, "resolved_model", lambda: "some/model")
    sys.path.insert(0, str(PLUGIN))
    import tool_roles

    ctx = SimpleNamespace(trace=SimpleNamespace(abs=FIX_DIR / "trace.jsonl"), raw=[{"stream": "stdout", "path": str(FIX_DIR / "stdout.jsonl.gz")}])
    out = tool_roles.labels({}, ctx, [])
    assert out["evidence"][-1] == {"note": "classifier model: some/model"}


def test_what_labels_outcome_writes_is_what_labels_by_call_reads_back():
    c = make_call("Bash", {"command": "python3 x.py"}, "text")
    notes = outcomes.label_notes([c], ask=stub_ask)
    prior = [SimpleNamespace(expectation="roles.labels", outcome=outcomes.labels_outcome(notes, "some/model"))]
    assert outcomes.labels_by_call(prior) == {c.ref: notes[0]}


def test_the_stderr_reason_passes_through_redact(monkeypatch, capsys):
    import types

    fake = types.ModuleType("rivault")
    fake.load_config = lambda: types.SimpleNamespace(all_secrets=lambda: ["SEKRET-VALUE"])
    fake.redact = lambda text, secrets: text.replace(secrets[0], "[redacted]")
    monkeypatch.setitem(sys.modules, "rivault", fake)

    def down(command, output):
        raise ConnectionError("denied for key SEKRET-VALUE")

    assert labels.classify_residue("python3 x.py", "text", ask=down)[0] is None
    err = capsys.readouterr().err
    assert "classifier unavailable" in err and "SEKRET-VALUE" not in err and "[redacted]" in err
