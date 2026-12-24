# candler-evaluator

`candler-evaluator` is the Python helper for writing evaluator plug-ins for
[Candler](https://github.com/CrackingShells/Candler), which runs LLM-based agents under controlled
conditions and grades what they did. A plug-in is a Python module of grading functions. The helper
runs it as a process of its own, speaks Candler's evaluator protocol on stdin and stdout, isolates
each item, reports the identity of the plug-in's instruments and checks every message against
models generated from Candler's wire schemas.

```sh
pip install candler-evaluator
```

It needs Python 3.10 or later, on Linux or macOS. The version is `0.y.z`, so a release that moves
the middle number may break a plug-in, and one that moves only the last does not; the
[changelog](https://github.com/CrackingShells/Candler/blob/main/python/candler-evaluator/CHANGELOG.md)
says which.

## Writing a plug-in

A plug-in is a module. It exposes `KINDS`, a mapping from a kind's name to the function that
grades one item. It gives its own name and version as `NAME` and `VERSION`, or takes them from the
installed distribution that `DIST` names. It may also expose `INSTRUMENTS`, `KIND_SPECS` and
`DETERMINISTIC`. A module with no `KINDS` is refused. The docstrings of the package are the source
of the API; this page says each part once.

Save this as `my_plugin.py`:

```python
NAME = "my-plugin"
VERSION = "0.1.0"


def ok(params, context, prior):
    return {"status": "pass", "evidence": [{"note": "ok"}]}


KINDS = {"ok": ok}
```

Candler starts it with the command the plug-in's manifest names, which runs this in an
environment where both the helper and the module can be imported:

```sh
python -m candler_evaluator my_plugin
```

- **A kind** is a function `kind(params, context, prior)`. `params` is the suite entry's params,
  `context` is a `RunContext` and `prior` holds the outcome records already made for the run.
  It returns an `Outcome` or a mapping with the same keys: `status` (one of `pass`, `fail`,
  `blocked`, `not_measured`, `not_applicable`) and the optional `value`, `weight`, `cause` and
  `evidence`. The helper checks the result against the outcome rules.
- **`RunContext`** is what a kind may read of one run: `root`, `artifacts`, `metadata`,
  `scratch`, `run`, `raw`, `trace`, `manifest`, `artifact_files`, `snapshots` and `inputs`. A
  kind never imports the class; it reads the object it is given. `trace` and `manifest` are a
  `ServedFile` (`path` relative to `root`, `abs`, `sha256`) or `None`; `raw` is a tuple of
  mappings with `stream`, `path` (absolute, a gzip-compressed `.jsonl.gz` file) and `sha256`.
  `candler_evaluator.read_trace(context.trace)` yields the trace's records as models generated
  from `normalised-trace.schema.json` and raises `pydantic.ValidationError` at a line those
  models refuse: not JSON, an unknown field, a `null` on an optional field or a wrong type. It
  raises `TraceOrderError`, a `ValueError`, for a file out of order, as Candler's reader refuses it: an empty file, a
  record before the header, a second header, a session after an event, a session declared twice.
  It does not check the rules that relate records, such as `seq` gaps.
- **`needs`** says what a kind reads: `artifacts` (globs), `inputs`, `metadata` (field paths),
  `snapshots`, `trace`, `raw` and `manifest` (the last three are booleans). It is set per kind in
  `KIND_SPECS`. A request is served the union of the needs of the kinds it sends, so a part is
  served when a kind of the request declares it, and every kind of the request can read it.
  Declaring `trace` hands the kind the run's system text and first message verbatim
  (`context_start`), which may be the treatment under test.
- **`params_schema`** is the JSON Schema of a kind's params, also set per kind in `KIND_SPECS`.
  `default_deadline_ms` sits beside them.

