"""Guards run on the real pool (kit/pool, git-ignored, rebuilt by build_pool.py); they skip when it is absent."""

import sys
from pathlib import Path

import pytest

KIT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(KIT / "pool"))
from build_pool import split_lines  # noqa: E402

from colgrep_study.align import LineIndex  # noqa: E402
from colgrep_study.trace_calls import Call  # noqa: E402

POOL = KIT / "pool"
FIX_DIR = Path(__file__).parent / "fixtures" / "md_run"


@pytest.fixture(scope="session")
def index():
    if not (POOL / "lines.sqlite").exists():
        pytest.skip("kit/pool/lines.sqlite is absent: run kit/pool/build_pool.py")
    return LineIndex(POOL / "lines.sqlite", POOL / "manifest.json")


def pool_file(index, kind: str, min_lines: int, max_lines: int = 10**9, avoid: str = "") -> tuple[str, list[str]]:
    """The first pool file of that kind (sorted by path) with a line count in range, and its lines."""
    for path in sorted(index.files):
        f = index.files[path]
        if f["kind"] == kind and min_lines <= f["lines"] <= max_lines:
            text = (POOL / "files" / path).read_text()
            if not avoid or avoid not in text:
                return path, split_lines(text)
    raise LookupError((kind, min_lines))


@pytest.fixture(scope="session")
def md_long(index):
    return pool_file(index, "md", 300, 600)


@pytest.fixture(scope="session")
def md_short(index):
    return pool_file(index, "md", 40, 80)


@pytest.fixture(scope="session")
def code_file(index):
    return pool_file(index, "code", 40, 200)


def make_call(tool: str, inputs: dict, output: str, seq: int = 1, file: dict | None = None) -> Call:
    return Call(seq=seq, ref=f"event:s#{seq}", tool=tool, inputs=inputs, output=output, file=file or {})


def stub_ask(command: str, output: str) -> tuple[str, str]:
    """A classifier that calls every residue a read; the guards that need another answer pass their own."""
    return "read", "stub-model"


def numbered(lines: list[str], start: int = 1) -> str:
    """Claude Code's Read output and `cat -n`: a line number, a tab, the line."""
    return "\n".join(f"{start + i:6d}\t{line}" for i, line in enumerate(lines))


@pytest.fixture(autouse=True)
def _cache(tmp_path, monkeypatch):
    monkeypatch.setenv("COLGREP_STUDY_CACHE", str(tmp_path / "cache"))


@pytest.fixture(scope="session")
def md_plain(index):
    """A short md file that never says `colgrep` (a residue whose output says it is a colgrep search by rule)."""
    return pool_file(index, "md", 40, 80, avoid="colgrep")
