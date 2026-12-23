"""Check a built wheel by installing it and using it, outside the checkout.

    python3 scripts/check_wheel.py <dist>/candler_evaluator-X.Y.Z-py3-none-any.whl

The wheel goes into a new virtual environment in a temporary directory, with the example echo
plug-in beside it.

Guards: the wheel holds every module of the package and names what it needs, and the helper
installed from it answers `describe`.
Oracle: the modules are those of the source tree; the answer is the name and the one kind that
`examples/echo_plugin/echo_plugin.py` declares.
Bite: leave a module out of the wheel in `pyproject.toml`; one imported only while serving
`evaluate`, such as `_models/outcome_record.py`, is caught by the imports alone.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import venv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCES = ROOT / "src"
REQUEST_ID = "0192f4e0-7b3a-7c1d-8a2e-4f5b6c7d8e9f"
REQUEST = {"jsonrpc": "2.0", "id": REQUEST_ID, "method": "describe", "params": {}}

# Imports each named module and refuses a package that is not the installed one.
IMPORT = """
import importlib, sys
for name in sys.argv[2:]:
    module = importlib.import_module(name)
    if module.__file__ is None:
        sys.exit(f"{name} is in the wheel without its __init__.py")
    if not module.__file__.startswith(sys.argv[1]):
        sys.exit(f"{name} was imported from {module.__file__}, not from the wheel")
"""


def modules() -> list[str]:
    """The modules of the source tree, except `__main__`, which the exchange runs."""
    names = []
    for path in sorted(SOURCES.rglob("*.py")):
        parts = list(path.relative_to(SOURCES).with_suffix("").parts)
        if parts[-1] == "__main__":
            continue
        if parts[-1] == "__init__":
            parts.pop()
        names.append(".".join(parts))
    return names


def run(step: str, command: list, work: Path, stdin: str = "") -> str:
    """Run one step in `work`, away from the source tree; returns its stdout."""
    env = {
        key: value
        for key, value in os.environ.items()
        if key not in ("PYTHONPATH", "PYTHONHOME")
    }
    done = subprocess.run(
        command,
        cwd=work,
        env=env,
        input=stdin,
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )
    if done.returncode != 0:
        sys.exit(f"{step} failed, exit {done.returncode}:\n{done.stderr}{done.stdout}")
    return done.stdout


def check(wheel: Path, work: Path) -> None:
    environment = work / "venv"
    # Symlinks, as `python -m venv` uses: a copied interpreter may not find its libraries.
    venv.create(environment, with_pip=True, symlinks=True)
    python = environment / "bin" / "python"
    run(
        "installing the wheel", [python, "-m", "pip", "install", "--quiet", wheel], work
    )
    imports = [python, "-c", IMPORT, str(environment), *modules()]
    run("importing the modules", imports, work)

    shutil.copy(ROOT / "examples" / "echo_plugin" / "echo_plugin.py", work)
    stdout = run(
        "serving the echo plug-in",
        [python, "-m", "candler_evaluator", "echo_plugin"],
        work,
        json.dumps(REQUEST) + "\n",
    )
    frames = [json.loads(line) for line in stdout.splitlines()]
    answers = [frame for frame in frames if frame.get("id") == REQUEST_ID]
    result = answers[0].get("result") if len(answers) == 1 else None
    if (
        result is None
        or result["name"] != "echo"
        or [spec["kind"] for spec in result["kinds"]] != ["echo"]
    ):
        sys.exit(f"`describe` was not answered as the echo plug-in:\n{stdout}")


def main(argv: list[str]) -> None:
    if len(argv) != 1:
        sys.exit("usage: python3 scripts/check_wheel.py <wheel>")
    wheel = Path(argv[0]).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        # The real path, so that it prefixes each module's `__file__` on macOS too.
        check(wheel, Path(tmp).resolve())
    print(f"{wheel.name}: installed, imported and answered `describe`")


if __name__ == "__main__":
    main(sys.argv[1:])
