"""The classifier for the residue: a shell command whose producing stage the role table does not know.

One RiVault pick-one (JEV-like) question per residue (the call's command and its truncated output), cached by sha256 under `$COLGREP_STUDY_CACHE`
(a file per command, written by atomic rename) and bounded to 4 requests in flight across all
evaluator processes by a file-lock semaphore in the same directory. A failure of any kind returns
None: the caller records the call as `unparsed`, so `roles.labels` still passes (S3).
"""

from __future__ import annotations

import fcntl
import hashlib
import json
import os
import sys
import tempfile
import time
from collections.abc import Callable
from contextlib import contextmanager
from pathlib import Path

SLOTS = 4
WORDING_VERSION = "roles-2"  # a reworded question makes new decisions: bump it, and the cache starts afresh
COMMAND_CHARS, OUTPUT_CHARS = 1000, 1500  # what the classifier is shown of a call
QUESTION = {
    "role": {
        "type": "choice",
        "instructions": "An agent explores a folder of documents and code with this shell command. The command and the start of its output are given. What does the command do for it?",
        "criteria": {
            "read": "prints the content of one or more files, whole or in part",
            "search": "searches files for a pattern or a meaning and prints the matches",
            "list": "lists file or directory names without their content",
            "write": "creates, changes or deletes files",
            "other": "anything else, such as printing text, arithmetic or changing directory",
        },
    }
}


def cache_dir() -> Path:
    path = Path(os.environ["COLGREP_STUDY_CACHE"])
    path.mkdir(parents=True, exist_ok=True)
    return path


def shown(command: str, output: str) -> tuple[str, str]:
    """The truncated command and output the classifier sees (and the cache key is made of)."""
    return command[:COMMAND_CHARS], output[:OUTPUT_CHARS]


def cache_key(command: str, output: str = "") -> str:
    c, o = shown(command, output)
    return hashlib.sha256(f"{WORDING_VERSION}\n{c}\n\x00\n{o}".encode()).hexdigest()


@contextmanager
def slot(directory: Path, wait_s: float = 120.0):
    """Hold one of SLOTS file locks (across processes); raise TimeoutError after `wait_s`."""
    (directory / "slots").mkdir(exist_ok=True)
    deadline = time.monotonic() + wait_s
    while True:
        for k in range(SLOTS):
            fd = os.open(directory / "slots" / f"{k}.lock", os.O_CREAT | os.O_RDWR)
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                os.close(fd)
                continue
            try:
                yield
            finally:
                fcntl.flock(fd, fcntl.LOCK_UN)
                os.close(fd)
            return
        if time.monotonic() > deadline:
            raise TimeoutError("no classifier slot free")
        time.sleep(0.2)


def _rivault():
    sys.path.insert(0, os.environ.get("RIVAULT_SCRIPTS", str(Path.home() / ".claude/skills/using-rivault/scripts")))
    import rivault  # noqa: PLC0415

    return rivault


def ask_rivault(command: str, output: str) -> tuple[str, str]:
    """One pick-one call: (role, model). The key is read by rivault itself from the variable it names; it is never handled here.
    The model is the `jev` default of the using-rivault configuration, resolved at call time."""
    rivault = _rivault()
    cfg = rivault.load_config()
    model = cfg.default_models["jev"]
    c, o = shown(command, output)
    reply = cfg.client("jev").post_json("typesafe/v1/systemone", {"model": model, "state": {"command": c, "output": o}, "questions": QUESTION}, root="base")
    return reply["answers"]["role"]["choice"], model


def resolved_model() -> str | None:
    """The `jev` model of the using-rivault configuration, or None when it cannot be read (no request is made)."""
    try:
        return _rivault().load_config().default_models["jev"]
    except Exception:  # noqa: BLE001 - a missing configuration must not fail roles.labels
        return None


def _redacted(text: str) -> str:
    try:
        rivault = _rivault()
        return rivault.redact(text, rivault.load_config().all_secrets())
    except Exception:  # noqa: BLE001 - a broken redactor must not leak: print the type only
        return "(message withheld: redaction unavailable)"


def classify_residue(command: str, output: str = "", ask: Callable[[str, str], tuple[str, str]] | None = None) -> tuple[str | None, str, str | None]:
    """(role, cache key, model). The role is None when the classifier could not answer (the call is `unparsed`)."""
    ask = ask or ask_rivault
    directory = cache_dir()
    key = cache_key(command, output)
    path = directory / f"{key}.json"
    if path.exists():
        hit = json.loads(path.read_text())
        return hit["role"], key, hit.get("model")
    try:
        with slot(directory):
            role, model = ask(command, output)
    except Exception as err:  # noqa: BLE001 - key unset, VPN down, 429, timeout: all end as `unparsed`, never as a failure
        print(f"classifier unavailable: {type(err).__name__}: {_redacted(str(err))[:200]}", file=sys.stderr)  # stderr is the plug-in's log
        return None, key, None
    if role not in ("read", "search", "list", "write", "other"):
        return None, key, None
    fd, tmp = tempfile.mkstemp(dir=directory, suffix=".tmp")
    with os.fdopen(fd, "w") as fh:
        json.dump({"role": role, "wording": WORDING_VERSION, "model": model}, fh)
    os.replace(tmp, path)
    return role, key, model
