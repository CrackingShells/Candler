"""Evaluator plug-in `tool-roles` (probabilistic): the role of every tool call of a run.

A thin entry: the table walk, the classifier for the residue and the notes are in `colgrep_study`.
"""

from colgrep_study import labels as classifier
from colgrep_study import outcomes, trace_calls

NAME = "tool-roles"
VERSION = "0.1.0"
DETERMINISTIC = False  # the classifier answers the residue; its answers are replayable from the cache


def labels(params, context, prior):
    calls = list(trace_calls.calls(context.trace.abs, trace_calls.raw_stdout(context.raw)))
    return outcomes.labels_outcome(outcomes.label_notes(calls), classifier.resolved_model())


KINDS = {"labels": labels}
KIND_SPECS = {"labels": {"needs": {"trace": True, "raw": True}}}
