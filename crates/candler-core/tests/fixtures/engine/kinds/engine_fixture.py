"""The kinds of the engine guards: the helper's `ok` and `echo` kinds, a `fail`, a `counter`, and
`reads_manifest` and `reads_trace`, which declare one part of a run each.

The echo kind is the helper's own, with the needs of the parity suite so that the context it
echoes is the live one. `counter` keeps its count in the file named by its `file` param.
"""

from pathlib import Path

from echo_plugin import echo
from synthetic_plugin import ok

NAME = "engine"
VERSION = "0.1.0"

KIND_SPECS = {
    "echo": {
        "needs": {
            "artifacts": ["outputs/**"],
            "metadata": ["plan.prompt_domain_name"],
        }
    },
    "reads_manifest": {"needs": {"manifest": True}},
    "reads_trace": {"needs": {"trace": True}},
}


def fail(params, context, prior):
    return {"status": "fail", "evidence": [{"note": "fails on purpose"}]}


def counter(params, context, prior):
    path = Path(params["file"])
    count = int(path.read_text()) + 1 if path.exists() else 1
    path.write_text(str(count))
    return {"status": "pass", "value": {"kind": "count", "count": count}}


def reads_manifest(params, context, prior):
    return {"status": "pass", "evidence": [{"note": "manifest only"}]}


def reads_trace(params, context, prior):
    return {"status": "pass", "evidence": [{"note": "trace only"}]}


KINDS = {
    "ok": ok,
    "echo": echo,
    "fail": fail,
    "counter": counter,
    "reads_manifest": reads_manifest,
    "reads_trace": reads_trace,
}
