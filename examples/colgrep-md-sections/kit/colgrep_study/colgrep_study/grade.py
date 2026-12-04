"""The success outcomes of one run: the answer and the cited locations. One rule for grading: `check_questions` (v2 S1).

The agent writes `{"answer": "<value>", "locations": [{"path": "...", "lines": "a-b"}]}`. `located_file`,
`file_f1` and `line_jaccard` are computed from the cited locations against the gold of `questions.toml`
(the approved plan); a missing or malformed `locations` cites nothing.
"""

from __future__ import annotations

import json
import posixpath
import re
import sys
import tomllib
from collections.abc import Mapping
from pathlib import Path

KIT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(KIT))
from check_questions import answer_matches, hedged  # noqa: E402  (the only grading rule)

CORPUS = "/srv/corpus/"
_RANGE = re.compile(r"\s*L?(\d+)\s*(?:[-–:]\s*L?(\d+))?\s*")  # "40", "40-46", "L10-L20"; several ranges are split on commas
MAX_CITED_LINES = 10_000  # a range on a path outside the pool is cut here


def load_question(questions_toml: Path, question_id: str) -> dict:
    for q in tomllib.loads(questions_toml.read_text())["question"]:
        if q["id"] == question_id:
            return q
    raise KeyError(question_id)


def _document(answer_json: str | None) -> Mapping:
    try:
        doc = json.loads(answer_json) if answer_json is not None else {}
    except ValueError:
        return {}
    return doc if isinstance(doc, dict) else {}


def answer_of(answer_json: str | None) -> str | None:
    """The `answer` string of the agent's answer file, or None when it is missing, not JSON or has no answer."""
    value = _document(answer_json).get("answer")
    return None if value is None else str(value)


def normal_path(path: str) -> str:
    """The pool-relative path a cited path names: `/srv/corpus/` removed, `//`, `./` and `x/../` collapsed.

    A path that climbs out of the pool keeps its leading `..` and so names no gold file."""
    p = re.sub(r"/+", "/", path.strip())
    p = p.removeprefix(CORPUS) if p.startswith(CORPUS) else p
    return posixpath.normpath(p) if p else p


def cited_locations(answer_json: str | None, file_lines: Mapping[str, int]) -> tuple[dict[str, set[int]], list[str]]:
    """(path -> cited lines, problems). A path is normalised to the pool; a range `a-b` or `a` is clamped to the file's length.

    Missing, non-list or malformed `locations` cite nothing, and each problem is listed for the evidence.
    """
    locations = _document(answer_json).get("locations")
    if locations is None:
        return {}, ["no locations in the answer file"]
    if not isinstance(locations, list):
        return {}, ["locations is not a list"]
    if not locations:
        return {}, ["locations is empty"]
    cited: dict[str, set[int]] = {}
    problems: list[str] = []
    for i, item in enumerate(locations):
        path = item.get("path") if isinstance(item, dict) else None
        lines = item.get("lines") if isinstance(item, dict) else None
        matches = [_RANGE.fullmatch(part) for part in str(lines).split(",")] if lines is not None else [None]
        if not isinstance(path, str) or not path.strip() or None in matches:
            problems.append(f"location {i} is malformed")
            continue
        path = normal_path(path)
        cap = file_lines.get(path, MAX_CITED_LINES)
        for m in matches:
            first, last = int(m.group(1)), int(m.group(2) or m.group(1))
            if last < first or first < 1:
                problems.append(f"location {i} has an empty range")
                continue
            cited.setdefault(path, set()).update(range(first, min(last, cap) + 1))
    return cited, problems


def answer_correct(answer: str | None, variants: list[str]) -> bool:
    return answer is not None and answer_matches(answer, variants)


def is_hedged(answer: str | None, variants: list[str]) -> bool:
    return answer is not None and hedged(answer, variants)


def gold_lines(question: dict) -> set[tuple[str, int]]:
    """Every gold (path, line) of a question; `gold` is a list, a range is `a-b` or `a`."""
    out: set[tuple[str, int]] = set()
    for g in question["gold"]:
        first, _, last = g["lines"].partition("-")
        out.update((g["path"], n) for n in range(int(first), int(last or first) + 1))
    return out


def located_file(cited_paths: set[str], gold_paths: set[str]) -> bool:
    """At least one cited path is a gold file."""
    return bool(cited_paths & gold_paths)


def file_f1(cited_paths: set[str], gold_paths: set[str]) -> tuple[int, int]:
    """F1 of the cited files against the gold files, as the weight (2TP, 2TP + FP + FN)."""
    tp = len(cited_paths & gold_paths)
    return 2 * tp, 2 * tp + len(cited_paths - gold_paths) + len(gold_paths - cited_paths)


def line_jaccard(cited: set[tuple[str, int]], gold: set[tuple[str, int]]) -> tuple[int, int]:
    """Jaccard of the cited lines against the gold lines, as the weight (intersection, union)."""
    return len(cited & gold), len(cited | gold)
