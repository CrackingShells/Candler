"""Guards of trace reading on a few calls cut from a real sealed run (md arm, kit-store): span pairing, raw frame n + 1, Read's file record."""

from pathlib import Path

from colgrep_study.trace_calls import calls

FIX = Path(__file__).parent / "fixtures" / "md_run"


def load():
    return list(calls(FIX / "trace.jsonl", FIX / "stdout.jsonl.gz"))


def test_each_call_gets_the_output_of_its_own_result():
    colgrep, read, mkdir = load()
    assert (colgrep.tool, read.tool, mkdir.tool) == ("Bash", "Read", "Bash")
    assert colgrep.inputs["command"].startswith("colgrep") and "/srv/corpus/paper/" in colgrep.output
    assert read.output.startswith("900\t") and read.output.count("\n") == 199
    assert mkdir.output == "(Bash completed with no output)"


def test_read_carries_its_file_record_and_every_call_a_ref():
    _, read, _ = load()
    assert {k: read.file[k] for k in ("startLine", "numLines", "totalLines")} == {"startLine": 900, "numLines": 200, "totalLines": 1900}
    assert read.inputs["offset"] == 900 and read.inputs["limit"] == 200
    assert all(c.ref.startswith("event:") and c.ref.endswith(f"#{c.seq}") for c in load())
