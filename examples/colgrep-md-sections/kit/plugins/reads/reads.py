"""Evaluator plug-in `reads` (deterministic): what a run read, found and answered.

A thin entry over `colgrep_study`. Roles come from `prior[]` (the `roles.labels` notes), never from the
classifier, so a run graded twice from the same labels gives the same outcomes.
"""

from pathlib import Path

from colgrep_study import align, grade, outcomes, trace_calls

NAME = "reads"
VERSION = "0.1.0"
DETERMINISTIC = True
NEEDS = {
    "trace": True,
    "raw": True,
    "manifest": False,
    "artifacts": ["outputs/**"],
    "inputs": ["questions", "manifest", "lines"],
    "metadata": ["prompt.values"],
}


def _inputs(context):
    """The pool index, the run's question and the text of its answer file (None when absent)."""
    held = {i["kind"]: Path(i["path"]) for i in context.inputs}
    index = align.LineIndex(held["lines"] / "lines.sqlite", held["manifest"] / "manifest.json")
    question = grade.load_question(held["questions"] / "questions.toml", context.metadata["prompt.values"]["question"])
    answer = [f for f in context.artifact_files if f["path"] == "outputs/answer.json"]
    return index, question, Path(answer[0]["abs"]).read_text(encoding="utf-8") if answer else None


def _success(name):
    def kind(params, context, prior):
        index, question, answer = _inputs(context)
        stdout = trace_calls.raw_stdout(context.raw)
        termination = outcomes.termination_of(answer, trace_calls.result_subtype(stdout))
        inspected = []
        if termination == "capped_fallback":  # the files read stand in for the submission: needs the run's read events
            calls = list(trace_calls.calls(context.trace.abs, stdout))
            inspected = outcomes.inspected_paths(outcomes.analyse(calls, outcomes.labels_by_call(prior), index))
        return outcomes.success_outcomes(question, answer, index, termination, inspected)[name]

    return kind


def _summary(build):
    def kind(params, context, prior):
        index = _inputs(context)[0]
        calls = list(trace_calls.calls(context.trace.abs, trace_calls.raw_stdout(context.raw)))
        return build(outcomes.analyse(calls, outcomes.labels_by_call(prior), index))

    return kind


KINDS = {
    **{name: _success(name) for name in ("answer_correct", "located_file", "file_f1", "line_jaccard", "hedged", "termination")},
    "events": _summary(outcomes.events_outcome),
    "shown_chars": _summary(outcomes.shown_outcome),
    "search_calls": _summary(outcomes.search_outcome),
}
KIND_SPECS = {name: {"needs": NEEDS} for name in KINDS}
