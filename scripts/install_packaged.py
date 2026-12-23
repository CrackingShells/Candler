#!/usr/bin/env python3
"""Install `candler` from its packed crates, as `cargo install --locked candler` would from the registry.

    cargo publish --workspace --dry-run
    python3 scripts/install_packaged.py --root DIR

The dry run leaves one `.crate` file per published crate in `<target dir>/package/tmp-crate/`. This
script unpacks them into `DIR/packages/` and installs the packed `candler` into `DIR/bin/`, with
each other packed crate patched over crates.io, where this version of it is not yet published. The
build reads the unpacked files only: not the checkout, and not the copies cargo keeps under
`CARGO_HOME` of the crates it verified, which it does not refresh for a version it has seen.

It prints the commit the packed `candler` names, which is the commit its binary records.

Exit status: 0 installed; 1 the install failed; 2 the packed crates are missing or unreadable.
Python 3.12 or later, standard library only.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINARY = "candler"


class Unreadable(Exception):
    """The packed crates are missing or unreadable."""


def target_directory() -> Path:
    """The target directory cargo uses for this checkout, where the dry run left its files."""
    out = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=300,
    )
    return Path(json.loads(out.stdout)["target_directory"])


def unpack(packed: Path, into: Path) -> dict[str, Path]:
    """Unpacks every `.crate` file of `packed` into `into`; the directory of each, by crate name."""
    archives = sorted(packed.glob("*.crate"))
    if not archives:
        raise Unreadable(f"no .crate file in {packed}: run `cargo publish --workspace --dry-run`")
    shutil.rmtree(into, ignore_errors=True)
    into.mkdir(parents=True)
    crates: dict[str, Path] = {}
    for archive in archives:
        with tarfile.open(archive) as tar:
            tar.extractall(into, filter="data")
        directory = into / archive.name.removesuffix(".crate")
        manifest = tomllib.loads((directory / "Cargo.toml").read_text(encoding="utf-8"))
        name = manifest["package"]["name"]
        if name in crates:
            raise Unreadable(f"two versions of {name} in {packed}: remove the older .crate file")
        crates[name] = directory
    # Cargo rebuilds a path dependency when a file is newer than its last build, and packed files
    # all carry one old time: a later install into the same target directory would reuse the
    # earlier one's build.
    for file in into.rglob("*"):
        os.utime(file)
    if BINARY not in crates:
        raise Unreadable(f"no {BINARY} crate in {packed}")
    return crates


def toolchain() -> str:
    """The channel rust-toolchain.toml pins, which cargo does not see from outside the checkout."""
    pinned = tomllib.loads((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
    return pinned["toolchain"]["channel"]


def install(crates: dict[str, Path], root: Path, target: Path) -> None:
    command = ["cargo", "install", "--locked", "--path", str(crates[BINARY])]
    command += ["--root", str(root), "--target-dir", str(target)]
    for name, directory in crates.items():
        if name != BINARY:
            # A JSON string is a TOML basic string.
            command += ["--config", f"patch.crates-io.{name}.path={json.dumps(str(directory))}"]
    env = {**os.environ, "RUSTUP_TOOLCHAIN": toolchain()}
    subprocess.run(command, cwd=crates[BINARY].parent, env=env, check=True, timeout=1800)


def commit_of(crate: Path) -> str:
    info = json.loads((crate / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
    return info["git"]["sha1"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, required=True, help="where to install")
    args = parser.parse_args()
    root = args.root.resolve()
    try:
        target = target_directory()
        crates = unpack(target / "package" / "tmp-crate", root / "packages")
        commit = commit_of(crates[BINARY])
    except (Unreadable, OSError, KeyError, ValueError) as error:
        print(f"install_packaged: {error}", file=sys.stderr)
        return 2
    try:
        install(crates, root, target)
    except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
        print(f"install_packaged: {error}", file=sys.stderr)
        return 1
    print(f"installed {root / 'bin' / BINARY} from commit {commit}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
