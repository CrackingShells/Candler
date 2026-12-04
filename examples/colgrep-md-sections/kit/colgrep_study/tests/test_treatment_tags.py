"""The staged treatment repository: tags differ by the binary alone, hold no Dockerfile, and carry fixed dates."""

import subprocess
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2] / "treatment_repo"
pytestmark = pytest.mark.skipif(not (REPO / ".git").exists(), reason="run `commands.sh make_treatment` first")


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(REPO), *args], capture_output=True, text=True, check=True).stdout.strip()


def test_the_two_tags_differ_by_the_binary_and_nothing_else():
    assert git("diff", "--name-only", "colgrep-base", "colgrep-with-md-matches") == "docker/colgrep.gz"


def test_no_tag_holds_a_dockerfile_since_candler_builds_from_the_working_tree():
    for tag in ("colgrep-base", "colgrep-with-md-matches"):
        assert not [f for f in git("ls-tree", "-r", "--name-only", tag).splitlines() if f.endswith("Dockerfile")]


def test_the_tag_commits_carry_the_fixed_dates():
    dates = set(git("log", "--all", "--format=%aI %cI").replace(" ", "\n").splitlines())
    assert dates == {"2026-12-03T00:00:00Z"}
