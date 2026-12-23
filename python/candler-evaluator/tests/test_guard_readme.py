"""The example of the package page is a plug-in the helper serves."""

import json
import re

from conftest import ROOT


def test_the_example_of_the_readme_is_served(tmp_path, run_helper, vectors):
    """
    Guards: the first Python block of README.md, the page PyPI shows, is a plug-in.
    Oracle: the name and the one kind the block spells out, `my-plugin` and `ok`.
    Bite: rename `KINDS` in the block; the module is refused and nothing answers.
    """
    page = (ROOT / "README.md").read_text(encoding="utf-8")
    block = re.search(r"^```python\n(.*?)^```", page, re.MULTILINE | re.DOTALL)
    (tmp_path / "my_plugin.py").write_text(block[1], encoding="utf-8")
    request = json.loads((vectors / "valid" / "request_describe.json").read_text())

    done = run_helper("my_plugin", [request], path=tmp_path)

    frames = [json.loads(line) for line in done.stdout.splitlines()]
    results = [frame["result"] for frame in frames if "result" in frame]
    assert [(r["name"], [k["kind"] for k in r["kinds"]]) for r in results] == [
        ("my-plugin", ["ok"])
    ], done.stderr
