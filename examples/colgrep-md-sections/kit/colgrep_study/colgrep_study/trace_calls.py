"""The calls of one run: every tool call with its inputs and the text it returned (v2 A2).

Inputs are in `trace.jsonl` at `event.ext.input`, for every tool. The output text is only in
`raw/stdout.jsonl.gz`: a `tool_result` event's `raw_ref.frame` `n` is line `n + 1` of that file
(line 0 is the header), and the frame's text is one stream-json message whose `tool_result` block
carries the text. A call and its result share a `span`.
"""

from __future__ import annotations

import gzip
import json
from collections.abc import Iterator, Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from candler_evaluator import read_trace


@dataclass(frozen=True)
class Call:
    """One tool call. `ref` is the evidence reference `event:<session>#<seq>`."""

    seq: int
    ref: str
    tool: str
    inputs: Mapping[str, Any]
    output: str
    is_error: bool = False
    file: Mapping[str, Any] = field(default_factory=dict)  # Read's `tool_use_result.file` (startLine, numLines, totalLines)


def raw_stdout(context_raw) -> Path:
    """The path of the `stdout` raw stream among the `raw` entries of a run context."""
    for entry in context_raw:
        if entry["stream"] == "stdout":
            return Path(entry["path"])
    raise ValueError("the run has no stdout raw stream")


def _frames(path: Path) -> list[str]:
    with gzip.open(path, "rt", encoding="utf-8") as fh:
        return fh.read().splitlines()


def _result_text(message: Mapping[str, Any], span: str) -> tuple[str, bool, Mapping[str, Any]]:
    """The text, the error flag and Read's file record of the `tool_result` block for `span`."""
    for block in message.get("message", {}).get("content", []):
        if block.get("type") == "tool_result" and block.get("tool_use_id") == span:
            content = block.get("content", "")
            if isinstance(content, list):
                content = "\n".join(b.get("text", "") for b in content if b.get("type") == "text")
            file = (message.get("tool_use_result") or {}).get("file") if isinstance(message.get("tool_use_result"), dict) else None
            return str(content), bool(block.get("is_error")), file or {}
    return "", False, {}


def result_subtype(stdout: Path) -> str | None:
    """Claude Code's own verdict on how the session ended: the `subtype` of its last `result` message (`success`, `error_max_turns`, ...)."""
    subtype = None
    for frame in _frames(stdout)[1:]:
        try:
            message = json.loads(json.loads(frame)["data"]["text"])
        except (KeyError, TypeError, ValueError):
            continue
        if isinstance(message, dict) and message.get("type") == "result":
            subtype = message.get("subtype")
    return subtype


def calls(trace: Path | str, stdout: Path) -> Iterator[Call]:
    """Yield the run's tool calls in trace order, each with its output text (empty when it has no result)."""
    pending: dict[str, tuple[Any, Any, int, str]] = {}
    results: dict[str, tuple[int, int]] = {}
    session = ""
    for rec in read_trace(trace):
        if hasattr(rec, "id") and hasattr(rec, "source"):
            session = rec.id.root if hasattr(rec.id, "root") else str(rec.id)
        event = getattr(rec, "event", None)
        if event is None:
            continue
        kind = event.kind.root
        span = getattr(event.span, "root", None)  # an absent field is a sentinel, not None
        if kind.kind == "tool_call" and span:
            ext = event.ext if isinstance(event.ext, dict) else {}
            pending[span] = (kind.name, ext.get("input") or {}, event.seq, session)
        elif kind.kind == "tool_result" and span and hasattr(event.raw_ref, "frame"):
            results[span] = (event.raw_ref.frame, event.seq)
    frames = _frames(stdout)
    for span, (name, inputs, seq, sess) in sorted(pending.items(), key=lambda kv: kv[1][2]):
        text, error, file = "", False, {}
        if span in results:
            text, error, file = _result_text(json.loads(json.loads(frames[results[span][0] + 1])["data"]["text"]), span)
        yield Call(seq=seq, ref=f"event:{sess}#{seq}", tool=name, inputs=inputs, output=text, is_error=error, file=file)
