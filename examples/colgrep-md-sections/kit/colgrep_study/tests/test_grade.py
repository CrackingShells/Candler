"""Guards of grading: one rule, imported from check_questions, and the weights of the cited-location measures."""

import check_questions
import pytest

from colgrep_study import grade


@pytest.mark.parametrize("answer,variants,passes,is_hedged", check_questions.GRADER_CASES)
def test_the_graders_own_cases_hold_through_colgrep_study(answer, variants, passes, is_hedged):
    assert grade.answer_correct(answer, variants) == passes
    if passes:
        assert grade.is_hedged(answer, variants) == is_hedged


def test_the_grading_rule_is_the_one_in_check_questions():
    assert grade.answer_matches is check_questions.answer_matches
    assert grade.hedged is check_questions.hedged


def test_answer_file_parsing_and_grading():
    assert grade.answer_of('{"answer": "10.4 %", "locations": []}') == "10.4 %"
    assert grade.answer_of("not json") is None and grade.answer_of('{"x": 1}') is None and grade.answer_of(None) is None
    assert grade.answer_correct("10.4 %", ["10.4"]) and not grade.answer_correct("104", ["10.4"]) and not grade.answer_correct(None, ["10.4"])
    assert grade.is_hedged("107.7 or 107.1", ["107.7"]) and not grade.is_hedged("107.7", ["107.7"])


LINES = {"a.md": 50, "b.md": 8}


def test_cited_locations_are_normalised_clamped_and_unioned():
    doc = '{"answer": "1", "locations": [{"path": "/srv/corpus/a.md", "lines": "40-60"}, {"path": "./a.md", "lines": "3"}, {"path": "b.md", "lines": "2-4"}]}'
    cited, problems = grade.cited_locations(doc, LINES)
    assert cited == {"a.md": {3, *range(40, 51)}, "b.md": {2, 3, 4}} and not problems


@pytest.mark.parametrize(
    "doc,why",
    [
        (None, "no locations"),
        ('{"answer": "1"}', "no locations"),
        ('{"answer": "1", "locations": "a.md:3"}', "not a list"),
        ('{"answer": "1", "locations": [{"path": "a.md"}]}', "malformed"),
        ('{"answer": "1", "locations": [{"path": "a.md", "lines": "x-y"}]}', "malformed"),
        ('{"answer": "1", "locations": [{"path": "a.md", "lines": "9-3"}]}', "empty range"),
        ("not json", "no locations"),
        ('{"answer": "1", "locations": []}', "locations is empty"),
    ],
)
def test_missing_or_malformed_locations_cite_nothing_and_say_why(doc, why):
    cited, problems = grade.cited_locations(doc, LINES)
    assert cited == {} and why in " ".join(problems)


def test_f1_and_jaccard_weights_and_located():
    assert grade.file_f1({"a", "b"}, {"a", "c"}) == (2, 4)  # TP 1, FP 1, FN 1
    assert grade.file_f1({"a"}, {"a"}) == (2, 2) and grade.file_f1(set(), {"a"}) == (0, 1)
    assert grade.line_jaccard({("a", 1), ("a", 2)}, {("a", 2), ("a", 3)}) == (1, 3)
    assert grade.located_file({"x/a.md"}, {"x/a.md", "x/b.md"}) and grade.located_file({"a", "c"}, {"a"}) and not grade.located_file({"c"}, {"a"}) and not grade.located_file(set(), {"a"})


def test_gold_is_a_list_of_ranges():
    q = {"gold": [{"path": "p", "lines": "3-4"}, {"path": "p", "lines": "9"}]}
    assert grade.gold_lines(q) == {("p", 3), ("p", 4), ("p", 9)}


def test_the_success_outcomes_come_from_the_citation(index):
    from colgrep_study import outcomes
    from conftest import POOL

    q = grade.load_question(POOL.parent / "questions.toml", "paper-deep-05")
    gold = q["gold"][0]
    ok = f'{{"answer": "0.75", "locations": [{{"path": "/srv/corpus/{gold["path"]}", "lines": "{gold["lines"]}"}}]}}'
    out = outcomes.success_outcomes(q, ok, index)
    assert [out[k]["status"] for k in ("answer_correct", "located_file", "file_f1", "line_jaccard")] == ["pass"] * 4
    none = outcomes.success_outcomes(q, '{"answer": "0.75"}', index)
    assert none["answer_correct"]["status"] == "pass" and none["located_file"]["status"] == "fail"
    assert none["file_f1"]["weight"] == {"num": 0, "den": 1} and "no locations" in none["located_file"]["evidence"][0]["note"]
    missing = outcomes.success_outcomes(q, None, index)
    assert missing["answer_correct"]["status"] == "fail" and "no answer file" in missing["located_file"]["evidence"][0]["note"]


def test_a_mixed_citation_of_a_gold_and_a_stray_file_is_located():
    assert grade.located_file({"a", "c"}, {"a"}) and not grade.located_file({"c", "d"}, {"a"})


@pytest.mark.parametrize(
    "lines,expected",
    [("3-5,9-10", {3, 4, 5, 9, 10}), ("L10-L12", {10, 11, 12}), ("L7", {7}), ("3-5, 9", {3, 4, 5, 9})],
)
def test_several_ranges_and_an_l_prefix_are_accepted(lines, expected):
    cited, problems = grade.cited_locations(f'{{"locations": [{{"path": "a.md", "lines": "{lines}"}}]}}', LINES)
    assert cited == {"a.md": expected} and not problems


def test_paths_are_cleaned_and_one_that_escapes_the_pool_is_no_gold_file():
    assert grade.normal_path("/srv/corpus//docs//a.md") == "docs/a.md" and grade.normal_path("./docs/../docs/a.md") == "docs/a.md"
    escaped = grade.normal_path("/srv/corpus/../../etc/passwd")
    assert escaped.startswith("..") and not grade.located_file({escaped}, {"etc/passwd"})


def test_a_range_on_a_path_outside_the_pool_is_cut_at_the_documented_cap():
    cited, _ = grade.cited_locations('{"locations": [{"path": "nowhere.md", "lines": "1-99999"}]}', LINES)
    assert len(cited["nowhere.md"]) == grade.MAX_CITED_LINES


def test_the_hedged_count_follows_the_answer(index):
    from colgrep_study import outcomes
    from conftest import POOL

    q = grade.load_question(POOL.parent / "questions.toml", "paper-deep-05")
    count = lambda ans: outcomes.success_outcomes(q, f'{{"answer": "{ans}"}}', index)["hedged"]["value"]["counts"]["hedged"]  # noqa: E731
    assert count("0.75 or 0.5") == 1 and count("0.75") == 0


def _q(index):
    from conftest import POOL

    return grade.load_question(POOL.parent / "questions.toml", "paper-deep-05")


GOOD = '{"answer": "0.75", "locations": [{"path": "%s", "lines": "1097-1102"}]}'


@pytest.mark.parametrize(
    "answer,subtype,expected",
    [
        ('{"answer": "1"}', "success", "submitted"),
        ('{"answer": "1"}', "error_max_turns", "capped_submitted"),
        (None, "error_max_turns", "capped_fallback"),
        (None, "success", "other_no_answer"),
        (None, None, "other_no_answer"),
        (None, "error_during_execution", "other_no_answer"),  # another way to fail is not a cap
        ('{"answer": "1"}', "error_during_execution", "submitted"),
        ("not json", "error_max_turns", "capped_submitted"),  # a file was written, whatever it holds
    ],
)
def test_a_run_ends_in_one_category_from_the_answer_file_and_claude_codes_result_subtype(answer, subtype, expected):
    from colgrep_study import outcomes

    assert outcomes.termination_of(answer, subtype) == expected


def test_the_result_subtype_is_read_from_the_last_result_message(tmp_path):
    import gzip
    import json as j

    from colgrep_study import trace_calls

    def frame(message):
        return j.dumps({"data": {"text": j.dumps(message)}})

    path = tmp_path / "stdout.jsonl.gz"
    with gzip.open(path, "wt") as fh:
        fh.write("\n".join(["{}", frame({"type": "assistant"}), frame({"type": "result", "subtype": "success"}), frame({"type": "result", "subtype": "error_max_turns"}), "not a frame"]) + "\n")
    assert trace_calls.result_subtype(path) == "error_max_turns"
    with gzip.open(path, "wt") as fh:
        fh.write("\n".join(["{}", frame({"type": "assistant"})]) + "\n")
    assert trace_calls.result_subtype(path) is None


def test_the_category_is_a_descriptive_outcome_with_one_count_set(index):
    from colgrep_study import outcomes

    out = outcomes.success_outcomes(_q(index), '{"answer": "0.75"}', index, "capped_submitted")["termination"]
    assert out["status"] == "pass" and out["value"]["counts"] == {"submitted": 0, "capped_submitted": 1, "capped_fallback": 0, "other_no_answer": 0}


def test_a_capped_run_with_no_answer_is_scored_from_the_files_it_inspected(index):
    from colgrep_study import outcomes

    q = _q(index)
    gold = sorted({g["path"] for g in q["gold"]})
    stray = next(p for p in sorted(index.files) if p not in gold)
    out = outcomes.success_outcomes(q, None, index, "capped_fallback", [*gold, stray])
    assert out["answer_correct"]["status"] == "fail"  # the prediction is empty
    assert out["located_file"]["status"] == "pass"
    f1 = out["file_f1"]["weight"]
    assert 0 < f1["num"] < f1["den"]  # the gold file and a stray one: precision below 1
    assert out["line_jaccard"]["value"]["num"] == 0 and out["line_jaccard"]["value"]["den"] > 0 and out["line_jaccard"]["status"] == "fail"  # no lines cited
    assert "stand in for the submission" in out["file_f1"]["evidence"][0]["note"]


def test_a_fallback_with_no_read_event_cites_nothing(index):
    from colgrep_study import outcomes

    out = outcomes.success_outcomes(_q(index), None, index, "capped_fallback", [])
    assert [out[k]["status"] for k in ("answer_correct", "located_file", "file_f1", "line_jaccard")] == ["fail"] * 4
    assert out["file_f1"]["value"]["num"] == 0


def test_a_submitted_run_is_graded_from_its_answer_file_even_when_capped_after_it(index):
    from colgrep_study import outcomes

    q = _q(index)
    gold = sorted({g["path"] for g in q["gold"]})
    out = outcomes.success_outcomes(q, GOOD % gold[0], index, "capped_submitted", ["paper/other.md"])
    assert out["located_file"]["status"] == "pass" and out["answer_correct"]["status"] == "pass"
    assert "stand in" not in str(out["file_f1"]["evidence"])  # the inspected files are ignored when a file was written


def test_inspected_means_read_not_merely_listed(index):
    from colgrep_study import outcomes
    from conftest import POOL, make_call

    path = next(p for p, f in sorted(index.files.items()) if f["kind"] == "md" and 40 <= f["lines"] <= 80)
    text = (POOL / "files" / path).read_text()
    made = [make_call("Bash", {"command": f"cat {path}"}, text, 1), make_call("Bash", {"command": f"grep -l x {path}"}, path, 2)]
    notes = outcomes.label_notes(made)
    a = outcomes.analyse(made, {n["call"]: n for n in notes}, index)
    assert outcomes.inspected_paths(a) == [path]
    assert outcomes.inspected_paths(outcomes.Analysis()) == []
