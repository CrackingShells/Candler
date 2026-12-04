"""`commands.sh evaluate` refuses, before it calls candler, when a prerequisite of the classifier is missing."""

import os
import subprocess
from pathlib import Path

import pytest

KIT = Path(__file__).resolve().parents[2]
RV = Path.home() / ".claude/skills/using-rivault/scripts/rv_config.py"
DUMMY_KEY = "not-a-real-key-0123456789"


def key_var() -> str:
    return subprocess.run(["python3", str(RV), "var", "jev"], capture_output=True, text=True, check=True).stdout.strip()


@pytest.fixture
def run(tmp_path):
    marker = tmp_path / "candler-was-called"
    fake = tmp_path / "candler"
    fake.write_text(f"#!/bin/sh\ntouch {marker}\n")
    fake.chmod(0o755)
    cert = tmp_path / "ca.pem"
    cert.write_text("")

    def go(drop: str = "", **env):
        base = {"PATH": os.environ["PATH"], "HOME": str(Path.home()), "CANDLER": str(fake), "CANDLER_STORE": str(tmp_path / "store"),
                "COLGREP_STUDY_CACHE": str(tmp_path / "cache"), "SSL_CERT_FILE": str(cert), key_var(): DUMMY_KEY, **env}
        base.pop(drop, None)
        r = subprocess.run(["sh", str(KIT / "commands.sh"), "evaluate"], env=base, capture_output=True, text=True, check=False)
        return r, marker.exists()

    return go


@pytest.mark.skipif(not RV.exists(), reason="the using-rivault skill is not installed")
@pytest.mark.parametrize("missing,word", [("KEY", "key variable"), ("COLGREP_STUDY_CACHE", "COLGREP_STUDY_CACHE"), ("SSL_CERT_FILE", "SSL_CERT_FILE"), ("CANDLER_STORE", "CANDLER_STORE")])
def test_a_missing_prerequisite_fails_loudly_before_candler_runs(run, missing, word):
    r, called = run(drop=key_var() if missing == "KEY" else missing)
    assert r.returncode != 0 and word in r.stderr and not called
    assert DUMMY_KEY not in r.stdout + r.stderr


@pytest.mark.skipif(not RV.exists(), reason="the using-rivault skill is not installed")
def test_a_certificate_path_that_is_no_file_fails_before_candler_runs(run, tmp_path):
    r, called = run(SSL_CERT_FILE=str(tmp_path / "missing.pem"))
    assert r.returncode != 0 and "SSL_CERT_FILE" in r.stderr and not called
