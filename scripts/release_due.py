#!/usr/bin/env python3
"""List the commits that call for a release, one `<sha> <subject>` line each.

A commit calls for a release when its type is `feat`, `fix`, `perf` or `revert`, or when it is
breaking whatever its type (`!` before the colon of the subject, or a `BREAKING CHANGE:` footer),
and it touches something published: a file of a published crate outside that crate's `tests/`, the
root `Cargo.toml` or `Cargo.lock`. Merge commits are left out. A release then ships every crate
whose package changed (CONTRIBUTING, Versioning).

    python3 scripts/release_due.py              from the last v<version> tag to HEAD
    python3 scripts/release_due.py <range>      over a git revision range

Run it inside the checkout. Exit status: 0 with or without lines; 2 when git or a manifest cannot
be read. The output carries the answer, never the status. Python 3.11 or later, standard library
only.
"""

import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

RELEASING_TYPES = frozenset({"feat", "fix", "perf", "revert"})
HEADER = re.compile(r"(?P<type>[a-z]+)(?:\([^)]*\))?(?P<bang>!?):")
FOOTER = re.compile(r"^BREAKING[ -]CHANGE: ", re.MULTILINE)
ROOT_FILES = frozenset({"Cargo.toml", "Cargo.lock"})


class Unreadable(Exception):
    """Git or a manifest cannot be read."""


def git(*args: str) -> str:
    try:
        done = subprocess.run(["git", *args], capture_output=True, check=False)
    except OSError as error:
        raise Unreadable(f"git: {error}") from error
    if done.returncode != 0:
        message = done.stderr.decode(errors="replace").strip()
        raise Unreadable(f"git {' '.join(args)}: {message}")
    return done.stdout.decode(errors="replace")


def manifest(path: Path) -> dict:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise Unreadable(f"{path}: {error}") from error


def published_crates(root: Path) -> list[str]:
    """The directories, relative to `root`, of the members that are published."""
    try:
        patterns = manifest(root / "Cargo.toml")["workspace"]["members"]
    except KeyError as error:
        raise Unreadable(f"Cargo.toml: no {error}") from error
    crates = []
    for pattern in patterns:
        for directory in sorted(root.glob(pattern)):
            package = manifest(directory / "Cargo.toml").get("package", {})
            if package.get("publish") not in (False, []):
                crates.append(directory.relative_to(root).as_posix())
    if not crates:
        raise Unreadable("Cargo.toml: no member is published")
    return crates


def calls_for_release(subject: str, body: str, files: list[str], crates: list[str]) -> bool:
    """Whether a commit with this message, touching `files`, calls for a release."""
    header = HEADER.match(subject)
    breaking = bool(header and header["bang"]) or FOOTER.search(body) is not None
    if not breaking and not (header and header["type"] in RELEASING_TYPES):
        return False
    return any(
        file in ROOT_FILES
        or any(
            file.startswith(f"{crate}/") and not file.startswith(f"{crate}/tests/")
            for crate in crates
        )
        for file in files
    )


def due(revisions: str | None) -> list[str]:
    root = Path(git("rev-parse", "--show-toplevel").rstrip("\n"))
    crates = published_crates(root)
    if revisions is None:
        tag = git("describe", "--tags", "--match", "v[0-9]*", "--abbrev=0", "HEAD").strip()
        revisions = f"{tag}..HEAD"
    lines = []
    for sha in git("rev-list", "--no-merges", "--end-of-options", revisions, "--").split():
        short, subject, body = git("log", "-1", "--format=%h%x00%s%x00%b", sha).split("\0", 2)
        files = git("diff-tree", "--no-commit-id", "--name-only", "-r", "--root", "-z", sha)
        if calls_for_release(subject, body, files.split("\0"), crates):
            lines.append(f"{short} {subject}")
    return lines


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("range", nargs="?", help="a git revision range")
    args = parser.parse_args()
    try:
        lines = due(args.range)
    except Unreadable as error:
        print(f"release_due: {error}", file=sys.stderr)
        return 2
    for line in lines:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
