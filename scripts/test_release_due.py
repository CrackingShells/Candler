#!/usr/bin/env python3
"""The guard of `release_due.py`: run it on a git repository built here.

    python3 scripts/test_release_due.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "release_due.py"

MANIFESTS = {
    "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n',
    "crates/core/Cargo.toml": '[package]\nname = "core"\n',
    "crates/cli/Cargo.toml": '[package]\nname = "cli"\n',
    "crates/support/Cargo.toml": '[package]\nname = "support"\npublish = false\n',
}

# (subject, body, the files the commit touches, whether it calls for a release)
CASES = [
    ("refactor(api): move a type", "BREAKING CHANGE: import it anew", "crates/core/src/a.rs", True),
    ("refactor(api): move another", "BREAKING-CHANGE: import it anew", "crates/core/src/b.rs", True),
    ("test(api)!: drop a helper", "", "crates/cli/src/c.rs", True),
    ("chore!: drop a flag", "", "crates/cli/src/d.rs", True),
    ("feat(cli): add a verb", "", "crates/cli/src/e.rs", True),
    ("fix(api): refuse bad input", "", "crates/core/src/f.rs", True),
    ("perf(api): read once", "", "crates/core/src/g.rs", True),
    ("revert(api): take the verb back", "", "crates/core/src/h.rs", True),
    ("fix(deps): require a newer parser", "", "Cargo.toml", True),
    ("fix(deps): lock the fixed parser", "", "Cargo.lock", True),
    ("refactor(api): split a module", "", "crates/core/src/i.rs", False),
    ("refactor(api): explain it", "No BREAKING CHANGE: here.", "crates/core/src/j.rs", False),
    ("style(api): format", "", "crates/core/src/k.rs", False),
    ("docs(readme): say how to install", "", "crates/cli/README.md", False),
    ("fix(api): steady a test", "", "crates/core/tests/it/l.rs", False),
    # Git lists the file under `tests/` first.
    ("fix(cli): mend it and its test", "", "crates/cli/tests/it/q.rs crates/core/src/q.rs", True),
    ("fix(evaluator-helper): close it", "", "python/helper/m.py", False),
    ("fix(test-suite): wait longer", "", "crates/support/src/n.rs", False),
    ("feat(repo): add a script", "", "scripts/o.py", False),
    ("fixup the build", "", "crates/core/src/p.rs", False),
]


class ReleaseDue(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.repo = Path(scratch.name)
        # No user or system configuration: no hook, signature or template reaches the repository.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(
            GIT_CONFIG_GLOBAL=os.devnull,
            GIT_CONFIG_NOSYSTEM="1",
            GIT_AUTHOR_NAME="a",
            GIT_AUTHOR_EMAIL="a@example.invalid",
            GIT_COMMITTER_NAME="a",
            GIT_COMMITTER_EMAIL="a@example.invalid",
        )
        self.git("init", "-q", "-b", "main")
        for file, text in MANIFESTS.items():
            self.write(file, text)
        self.commit("feat(repo): start", "")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True)

    def write(self, file, text):
        path = self.repo / file
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as out:
            out.write(text)

    def commit(self, subject, body):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", subject, "-m", body)

    def release_due(self, *args):
        return subprocess.run(
            [sys.executable, str(SCRIPT), *args],
            cwd=self.repo,
            env=self.env,
            capture_output=True,
            text=True,
            check=False,
        )

    def subjects(self, *args):
        done = self.release_due(*args)
        self.assertEqual(done.returncode, 0, done.stderr)
        return [line.split(" ", 1)[1] for line in done.stdout.splitlines()]

    def test_lists_the_commits_that_call_for_a_release(self):
        """Guards: a release is due exactly for a releasing type or a breaking change, on something
        published, since the last core tag.
        Oracle: the last column of CASES, written by hand from CONTRIBUTING, Versioning.
        Bite: footers ignored; `refactor` releasing; a crate's `tests/` or an unpublished member
        counting; only a commit's first file read; a merge listed for what it brought in; a root
        commit read as touching nothing; the range starting at another line's tag or at the first
        commit.
        """
        self.git("tag", "v0.1.0")
        for subject, body, files, _ in CASES:
            for file in files.split():
                self.write(file, "# x\n")
            self.commit(subject, body)
        # Another line's tag does not start the range.
        self.git("tag", "schemas@0.2.0")
        self.git("switch", "-q", "-c", "side")
        self.write("crates/core/src/side.rs", "# x\n")
        self.commit("refactor(api): tidy on the side", "")
        self.git("switch", "-q", "main")
        self.git("merge", "-q", "--no-ff", "side", "-m", "feat(repo)!: merge the side")

        expected = [subject for subject, _, _, due in CASES if due]
        self.assertCountEqual(self.subjects(), expected)
        self.assertCountEqual(self.subjects("v0.1.0..HEAD"), expected)
        self.assertEqual(self.subjects("HEAD^!"), [])
        # The first tag marks the root commit, which adds the manifests.
        self.assertEqual(self.subjects("v0.1.0"), ["feat(repo): start"])

    def test_what_cannot_be_read_is_an_error_not_an_empty_list(self):
        """Guards: a failure never passes for "nothing to release".
        Oracle: the exit status 2 of the script's contract.
        Bite: a git or manifest error answered with status 0 and no line.
        """
        self.assertEqual(self.release_due().returncode, 2, "no core tag")
        self.assertEqual(self.release_due("missing..HEAD").returncode, 2, "no such revision")
        self.write("crates/core/Cargo.toml", "[package\n")
        self.assertEqual(self.release_due("HEAD^!").returncode, 2, "a broken manifest")


if __name__ == "__main__":
    unittest.main()
