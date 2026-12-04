"""Guards of export.py on the hand-built fixtures: run B was evaluated twice (old request, new request)."""

import json
from pathlib import Path

import pytest

import export

FIX = Path(__file__).parent / "fixtures"
A, B = "a1b2c3-r1-a1", "d4e5f6-r1-a1"


def _docs(runs):
    docs = {r["run"]: json.loads((FIX / f"{r['run']}.json").read_text()) for r in runs}
    arms = {r["run"]: export.read_arm(json.loads((FIX / "manifests" / f"{r['run']}.json").read_text())) for r in runs}
    return docs, arms


@pytest.fixture(scope="module")
def frame():
    runs = export.read_runs(json.loads((FIX / "runs.json").read_text()))
    return export.to_dataset(runs, *_docs(runs))


def test_current_record_is_the_newest_request():
    outcomes = export.read_outcomes(json.loads((FIX / f"{B}.json").read_text()))
    current = export.current_records(outcomes)
    assert current["success.answer_correct"]["status"] == "pass"  # the old request said fail
    assert current["reads.events"]["value"]["counts"]["read_tool.md.partial"] == 2


def test_two_evaluators_for_one_expectation_are_refused():
    outcomes = export.read_outcomes(json.loads((FIX / f"{A}.json").read_text()))
    clone = dict(outcomes[0], evaluator="other@0.1.0")
    with pytest.raises(ValueError):
        export.current_records([*outcomes, clone])


def test_dataset_rows_use_the_current_record(frame):
    base, md = (frame[frame.arm == a].iloc[0] for a in ("colgrep-base", "colgrep-with-md-matches"))
    assert (base.ev_read_tool_md_whole, md.ev_read_tool_md_whole) == (3, 0)
    assert md.ev_read_tool_md_partial == 2 and md.answer_correct == 1
    assert (md.rolesrc_table, md.rolesrc_unparsed) == (1, 1)  # the new labels, not the old
    assert base.search_calls == 9 and base.tok_cache_read == 150000
    assert base.file_f1 == pytest.approx(2 / 3)  # weight num/den, though the status is fail
    assert (base.stratum, base.source) == ("deep_md", "paper")


def test_columns_match_the_dictionary(frame):
    assert list(frame.columns) == export.columns()


def test_a_valid_attempt_is_kept_over_an_invalid_one_whatever_its_number():
    # analyze counts every valid attempt and has no replacement rule: an invalid attempt 2 must not displace a valid attempt 1
    runs = export.read_runs(json.loads((FIX / "runs.json").read_text()))
    docs, arms = _docs(runs)
    retry = dict(runs[0], run="a1b2c3-r1-a2", attempt=2, integrity="invalid")
    docs[retry["run"]], arms[retry["run"]] = docs[A], arms[A]
    out = export.to_dataset([*runs, retry], docs, arms)
    assert len(out) == 2 and (out.integrity == "invalid").sum() == 0
    first_invalid = dict(runs[0], integrity="invalid")
    out = export.to_dataset([first_invalid, dict(retry, integrity="valid")], docs, arms)
    assert len(out) == 1 and out.integrity.iloc[0] == "valid"


def test_the_newest_request_is_the_largest_id_not_the_first_in_the_list():
    outcomes = export.read_outcomes(json.loads((FIX / f"{B}.json").read_text()))
    shuffled = sorted(outcomes, key=lambda o: o["request"])  # oldest first: the opposite of inspect's order
    assert export.current_records(shuffled)["success.answer_correct"]["status"] == "pass"
    assert export.current_records(outcomes)["success.answer_correct"]["request"] == export.current_records(shuffled)["success.answer_correct"]["request"]


def test_hedged_is_read_from_the_descriptive_counts_record(frame):
    # success.hedged is a counts record {hedged: 0 | 1}, not a gate: its value is read, never its status
    base, md = (frame[frame.arm == a].iloc[0] for a in ("colgrep-base", "colgrep-with-md-matches"))
    assert (base.hedged, md.hedged) == (0, 1)
    outcomes = export.read_outcomes(json.loads((FIX / f"{A}.json").read_text()))
    missing = [o for o in outcomes if o["expectation"] != "success.hedged"]
    assert export._hedged(export.current_records(missing).get("success.hedged")) is None


def test_a_model_alias_is_exported_as_its_real_name_and_a_real_name_passes_through():
    runs = export.read_runs(json.loads((FIX / "runs.json").read_text()))
    docs, arms = _docs(runs)
    aliased = [dict(r, comparable={**r["comparable"], "model.id": "RiVault/Reasoning-Small"}) for r in runs]
    assert set(export.to_dataset(aliased, docs, arms).model) == {"Qwen/Qwen3.8-27B"}
    assert "Qwen/Qwen3.8-27B" in set(export.to_dataset(runs, docs, arms).model)


def test_the_classifier_model_note_is_not_a_label_note():
    import export

    record = {"status": "pass", "evidence": [{"ref": "event:s#1", "note": '{"src": "table"}'}, {"note": "classifier model: some/model"}]}
    assert export._label_sources(record)["rolesrc_table"] == 1


def test_termination_is_the_category_set_in_the_descriptive_counts_record():
    record = lambda counts, status="pass": {"status": status, "value": {"kind": "counts", "counts": counts}}  # noqa: E731
    cats = {"submitted": 0, "capped_submitted": 0, "capped_fallback": 0, "other_no_answer": 0}
    assert export._termination(record({**cats, "capped_fallback": 1})) == "capped_fallback"
    assert export._termination(record({**cats, "submitted": 1})) == "submitted"
    assert export._termination(None) is None and export._termination(record({**cats, "submitted": 1}, "not_measured")) is None
    assert "termination" in export.columns() and export.TERMINATION == "success.termination"


def test_the_dictionary_allows_exactly_the_kits_four_categories():
    import json

    variable = next(v for v in json.loads(export.DICTIONARY.read_text())["variables"] if v["name"] == "termination")
    assert variable["allowed_values"] == ["submitted", "capped_submitted", "capped_fallback", "other_no_answer"]
