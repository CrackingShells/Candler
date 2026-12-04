"""The outcomes the two plug-ins return: `roles.labels` (S3) and the `success.*` and `reads.*` outcomes.

Everything here is a function of the run's calls, the pool index and the question, so both
plug-ins stay thin entries over it. `reads` learns the roles of calls only from the `roles.labels`
notes that `prior[]` carries; it never imports `roles` or `labels`.
"""

from __future__ import annotations

import json
from collections import Counter
from dataclasses import dataclass, field

from . import align, grade
from .trace_calls import Call

ROLE_KEYS = ("read", "search", "list", "write", "other", "unparsed")
KINDS = ("md", "code", "other")
EVENT_KEYS = [f"{t}.{k}.{e}" for t in ("read_tool", "bash") for k in KINDS for e in ("whole", "partial")]
SHOWN_KEYS = [f"{r}.{k}" for r in ("read", "search", "list") for k in KINDS]
UNKNOWN_STAGE = "unknown"  # the classifier picks a role, not a command name


def note(payload: dict) -> str:
    return json.dumps(payload, separators=(",", ":"), sort_keys=False)


# ------------------------------------------------------------------ roles.labels


def label_notes(calls: list[Call], ask=None) -> list[dict]:
    """One note per call: its role, producing stage and parts, and whether the table, the classifier or nothing decided it.

    A residue that mentions colgrep, in its command or its output, is a colgrep search by the table and never
    goes to the classifier. Any other residue is sent to the classifier with its command and truncated output.
    """
    from . import labels, roles  # tool_roles only: `reads` never imports these

    out = []
    for call in calls:
        label = roles.label_call(call.tool, dict(call.inputs))
        command = str(call.inputs.get("command", ""))
        entry = {"call": call.ref, "role": label.role, "stage": label.stage, "src": label.src, "cache": None, "model": None,
                 "parts": [{"role": p.role, "stage": p.stage, "argv": list(p.argv), "notation": p.notation} for p in label.parts]}
        if label.src == "residue" and ("colgrep" in command.lower() or "colgrep" in call.output.lower()):
            entry.update(role="search", stage="colgrep.query", src="table", parts=[{"role": "search", "stage": "colgrep.query", "argv": []}])
        elif label.src == "residue":
            try:
                role, key, model = labels.classify_residue(command, call.output, ask=ask)
            except Exception:  # noqa: BLE001 - no cache dir, no classifier: unparsed, never a failure of roles.labels
                role, key, model = None, None, None
            words = list(align.command_words(command))
            entry.update(role=role or "unparsed", stage=UNKNOWN_STAGE, src="classifier" if role else "unparsed", cache=key, model=model,
                         parts=[{"role": role, "stage": UNKNOWN_STAGE, "argv": words}] if role else [])
        out.append(entry)
    return out


def labels_outcome(notes: list[dict], model: str | None = None) -> dict:
    """Always `pass`. The evidence ends with the classifier model the configuration resolved, used or not."""
    counts = Counter(n["role"] for n in notes)
    return {
        "status": "pass",
        "value": {"kind": "counts", "counts": {k: counts.get(k, 0) for k in ROLE_KEYS}},
        "evidence": [*({"ref": n["call"], "note": note(n)} for n in notes), {"note": f"classifier model: {model or 'unresolved'}"}],
    }


# ------------------------------------------------------------------ reads


@dataclass
class Analysis:
    """What a run read and searched: the inputs of the `reads.*` outcomes."""

    events: list[dict] = field(default_factory=list)  # S2 notes, one per (read call, file)
    event_counts: Counter = field(default_factory=Counter)
    shown_chars: Counter = field(default_factory=Counter)
    search_calls: Counter = field(default_factory=Counter)


def labels_by_call(prior) -> dict[str, dict]:
    """The `roles.labels` notes of `prior[]`, keyed by call ref."""
    out: dict[str, dict] = {}
    for record in prior:
        if record.expectation == "roles.labels":
            for item in record.outcome.get("evidence", []):
                if item.get("ref") and item.get("note"):  # per-call notes; the model note has no ref
                    entry = json.loads(item["note"])
                    out[entry["call"]] = entry
    return out


def search_key(tool: str, stage: str) -> str:
    """How a search call is counted: `colgrep.<subcommand>`, `bash.<stage>` (`bash.unknown` for a classified one), or the built-in tool's name."""
    if tool != "Bash":
        return tool.lower()
    return stage if stage.startswith("colgrep.") else f"bash.{stage or UNKNOWN_STAGE}"


def _event(a: Analysis, call: Call, label: dict, stage: str, shown: align.Shown, index: align.LineIndex) -> None:
    cov = align.coverage(shown, index)
    ext = align.extent(cov)
    tool = "read_tool" if call.tool == "Read" else "bash"
    a.event_counts[f"{tool}.{shown.kind}.{ext}"] += 1
    a.shown_chars[f"read.{shown.kind}"] += shown.chars
    a.events.append(
        {
            "call": call.ref, "tool": tool, "stage": stage, "role": "read", "src": label["src"],
            "path": shown.path, "kind": shown.kind, "lines": len(shown.lines), "chars": shown.chars,
            "coverage": round(cov, 3), "extent": ext,
            "asked": align.asked_range(call.tool, dict(call.inputs), align.command_words(str(call.inputs.get("command", "")))),
        }
    )


def _notation(parts: list[dict]) -> str:
    """The `cat -A` family flags of the call's pipelines, as letters of `vET` (what `align` decodes)."""
    return "".join(sorted({ch for p in parts for ch in p.get("notation", "")}))


def _bash_events(a: Analysis, call: Call, label: dict, parts: list[dict], index: align.LineIndex) -> None:
    """Read events of one Bash call, each file attributed to the pipeline that names it.

    A file named by a read pipeline is a read event; a file named only by another pipeline (a search, a
    listing) is not; an unnamed file is a read event only when no other pipeline could have printed it.
    """
    read, other = [p for p in parts if p["role"] == "read"], [p for p in parts if p["role"] != "read"]
    named: dict[str, dict] = {}  # file -> the read pipeline that names it, directly or through a glob
    exact_read: list[str] = []
    scope_read: list[str] = []
    for p in read:
        exact, scope = align.operands_of("Bash", {}, p["argv"][1:], index)
        exact_read += exact
        scope_read += scope
        for path in (*exact, *scope):
            named.setdefault(path, p)
    named_other = [f for p in other for f in align.operands_of("Bash", {}, p["argv"][1:], index)[0]]
    printers_other = any(p["role"] in ("search", "list") for p in other)
    for shown in align.align_output(call.output, index, exact_read + named_other, scope=scope_read, best_only=True, notation=_notation(parts)):
        if shown.path in named:
            owner = named[shown.path]
        elif shown.path in named_other or printers_other:
            continue
        else:
            owner = read[0]
        _event(a, call, label, owner["stage"], shown, index)


def analyse(calls: list[Call], labels: dict[str, dict], index: align.LineIndex) -> Analysis:
    a = Analysis()
    for call in calls:
        label = labels.get(call.ref, {"role": "unparsed", "stage": "", "src": "unparsed", "parts": []})
        if call.is_error or label["role"] in ("unparsed", "write", "other"):
            continue
        parts = label.get("parts") or [{"role": label["role"], "stage": label["stage"], "argv": []}]
        if call.tool == "Read":
            shown = align.read_tool_shown(dict(call.inputs), dict(call.file), index)
            if shown is not None:
                _event(a, call, label, "read", shown, index)
            continue
        if any(p["role"] == "read" for p in parts):
            _bash_events(a, call, label, parts, index)
        printers = [p for p in parts if p["role"] in ("search", "list")]
        for p in printers:
            if p["role"] == "search":
                a.search_calls[search_key(call.tool, p["stage"])] += 1
        if printers and not any(p["role"] == "read" for p in parts):  # a mixed call's output cannot be split: nothing is attributed to search or list
            role = "search" if any(p["role"] == "search" for p in printers) else "list"
            for kind, chars in align.attribute_chars(call.output, index, _notation(parts)).items():
                a.shown_chars[f"{role}.{kind}"] += chars
    return a


def events_outcome(a: Analysis) -> dict:
    return {
        "status": "pass",
        "value": {"kind": "counts", "counts": {k: a.event_counts.get(k, 0) for k in EVENT_KEYS}},
        "evidence": [{"ref": e["call"], "note": note(e)} for e in a.events],
    }


def shown_outcome(a: Analysis) -> dict:
    return {"status": "pass", "value": {"kind": "counts", "counts": {k: a.shown_chars.get(k, 0) for k in SHOWN_KEYS}}}


def search_outcome(a: Analysis) -> dict:
    return {"status": "pass", "value": {"kind": "counts", "counts": dict(a.search_calls)}}


def _gate(ok: bool, text: str) -> dict:
    return {"status": "pass" if ok else "fail", "evidence": [{"note": text}]}


def _quality(pair: tuple[int, int], text: str) -> dict:
    num, den = pair
    return {
        "status": "pass" if num == den else "fail",
        "value": {"kind": "fraction", "num": num, "den": den},
        "weight": {"num": num, "den": den},
        "evidence": [{"note": text}],
    }


TERMINATIONS = ("submitted", "capped_submitted", "capped_fallback", "other_no_answer")
CAP_SUBTYPE = "error_max_turns"  # Claude Code's result subtype when the turn cap ended the session


def termination_of(answer_json: str | None, subtype: str | None) -> str:
    """How a run ended, from the answer file and Claude Code's own result subtype (never a turn count)."""
    capped = subtype == CAP_SUBTYPE
    if answer_json is not None:
        return "capped_submitted" if capped else "submitted"
    return "capped_fallback" if capped else "other_no_answer"


def inspected_paths(a: Analysis) -> list[str]:
    """The pool files the run read (at least one read event); a file only listed in search results is not inspected."""
    return sorted({e["path"] for e in a.events})


def success_outcomes(question: dict, answer_json: str | None, index: align.LineIndex, termination: str = "submitted", inspected: list[str] = ()) -> dict[str, dict]:
    """The success outcomes, from the answer file. A missing or unreadable file is an incorrect answer with no citation,
    never `not_measured`; the evidence says what was missing.

    A run the turn cap ended with no answer file (`capped_fallback`) has the files it inspected as its submission, as in the LightOn
    harness: `located_file` and `file_f1` are computed from them, `line_jaccard` cites no lines and scores zero, and `answer_correct`
    fails as ever (the prediction is empty). Every other run is graded from its answer file."""
    answer = grade.answer_of(answer_json)
    variants = question["answer_variants"]
    cited, problems = grade.cited_locations(answer_json, {p: f["lines"] for p, f in index.files.items()})
    if answer_json is None:
        problems = ["no answer file", *problems]
    if termination == "capped_fallback":
        cited = {path: set() for path in inspected}  # files, no lines
        problems = [f"capped with no answer file: the {len(cited)} files read stand in for the submission"]
    gold_paths = {g["path"] for g in question["gold"]}
    gold = grade.gold_lines(question)
    cited_lines = {(p, n) for p, ns in cited.items() for n in ns}
    detail = f"cited {len(cited)} files, {len(set(cited) & gold_paths)} gold of {len(gold_paths)}" + (f"; {'; '.join(problems)}" if problems else "")
    return {
        "answer_correct": _gate(grade.answer_correct(answer, variants), "no answer file" if answer_json is None else f"answer {answer!r}"),
        "located_file": _gate(grade.located_file(set(cited), gold_paths), detail),
        "file_f1": _quality(grade.file_f1(set(cited), gold_paths), detail),
        "line_jaccard": _quality(grade.line_jaccard(cited_lines, gold), f"cited {len(cited_lines)} lines, gold {len(gold)}" + (f"; {'; '.join(problems)}" if problems else "")),
        "hedged": {"status": "pass", "value": {"kind": "counts", "counts": {"hedged": int(grade.is_hedged(answer, variants))}}},
        "termination": {"status": "pass", "value": {"kind": "counts", "counts": {t: int(t == termination) for t in TERMINATIONS}}, "evidence": [{"note": termination}]},
    }
