#!/usr/bin/env python3
"""Run one job with an installed `candler`, on real Docker, against a scripted fake model.

    python3 smoke_installed.py --candler PATH --fakemodel DIR [--work DIR] [--commit SHA]

DIR of `--fakemodel` is `assets/docker/fakemodel` of the unpacked `candler-core` crate. No checkout
is read: this file, the binary, that directory and Docker are all it needs. The fake model answers
every request with "hello", so no real model is called and no real token is used.

The script writes a one-cell experiment and a user configuration below the work directory, builds
and starts the fake model, starts the job with `candler run`, follows it with `candler watch` and
reads the result with `candler inspect`. It passes when the job completed, its run is sealed, ended
`completed` with exit status 0 and valid integrity, records a clean build of the binary (of the
commit of `--commit`, when given), the model received an authenticated request, and no container or
network of the job is left.

On every exit, Ctrl-C included, it stops the job and removes what is its own: the job's containers
and networks, found by the job's label, the fake model's container and the fake model's image, by
its tag. The `candler-*` images the job built or found stay, as after any `candler run`: they are a
cache named by content, which later jobs on the machine use.

The work and the clean-up each have one deadline, which every wait draws from, so a hang ends with
the job's logs.

Exit status: 0 passed; 1 failed, with the job's logs on stderr. Python 3.10 or later, standard
library only.
"""

import argparse
import json
import os
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

# The credential the fake model demands: a value of this script, not a secret.
TOKEN = "smoke-fixture-token-0123456789"
SECRET = "FIXTURE_TOKEN"
MODEL = "c2"

# Seconds. WORK and CLEAN_UP together stay under the `timeout-minutes` of the CI job `installed`,
# so a hang is reported by this script and not cut off by a cancellation. WORK covers the builds
# of the images from nothing. DOCKER bounds one call that builds nothing.
WORK = 1440
CLEAN_UP = 240
DOCKER = 60
READY = 60

EXPERIMENT = """\
schema = "experiment/1"
replicates = 1
secrets = ["{secret}"]

[fixed]
permission_mode = "bypassPermissions"
"model.endpoint" = "{endpoint}"
"prompt.template" = "say hello"

[[factors]]
path = "model.id"
levels = ["{model}"]

[budget.per_run]
wall_s = 300

[harness]
name = "claude-code"
"""


class Failed(Exception):
    """The installed binary did not do its work, or the machine could not try it."""


# The time the phase in progress must end by, as `time.monotonic` counts.
deadline = 0.0


def call(command: list[str], cap: float = DOCKER, **kwargs) -> subprocess.CompletedProcess:
    """Runs `command` for at most `cap` seconds, and never past the deadline."""
    limit = min(cap, deadline - time.monotonic())
    if limit <= 0:
        raise Failed(f"{shlex.join(command)}: not run, the deadline has passed")
    try:
        return subprocess.run(
            command,
            capture_output=True,
            text=True,
            errors="replace",
            stdin=subprocess.DEVNULL,
            timeout=limit,
            **kwargs,
        )
    except subprocess.TimeoutExpired as error:
        raise Failed(f"{shlex.join(command)}: not done after {limit:.0f} s") from error


def must(command: list[str], cap: float = DOCKER, **kwargs) -> str:
    out = call(command, cap, **kwargs)
    if out.returncode != 0:
        raise Failed(f"{shlex.join(command)}: exit {out.returncode}\n{out.stdout}{out.stderr}")
    return out.stdout.strip()


def client(*words: str, cap: float = DOCKER) -> str:
    return must(["docker", *words], cap)


class Smoke:
    def __init__(self, candler: Path, fakemodel: Path, work: Path):
        self.candler = candler
        self.fakemodel = fakemodel
        self.work = work
        self.tag = f"candler-fakemodel:installed-{os.getpid()}"
        self.cidfile = work / "fake.cid"
        self.store = work / "state" / "candler" / "store"
        self.env = {
            **os.environ,
            "XDG_CONFIG_HOME": str(work / "config"),
            "XDG_STATE_HOME": str(work / "state"),
            SECRET: TOKEN,
        }
        self.env.pop("CANDLER_STORE", None)

    def candler_out(self, *words: str) -> str:
        return must([str(self.candler), *words], WORK, cwd=self.work, env=self.env)

    def start_fake(self) -> str:
        """Builds and starts the fake model; its address as the job's containers reach it."""
        if sys.platform == "linux":
            # A container of a Linux engine resolves no name of the host: use the bridge gateway.
            host = client(
                "network", "inspect", "bridge", "--format", "{{(index .IPAM.Config 0).Gateway}}"
            )
            listen = host
        else:
            host, listen = "host.docker.internal", "127.0.0.1"
        client(
            "build", "-q", "--label", "candler.test=installed", "-t", self.tag,
            str(self.fakemodel), cap=WORK,
        )
        client(
            "run", "-d", "--cidfile", str(self.cidfile), "--label", "candler.test=installed",
            "-p", f"{listen}::8443", "-e", f"FAKE_TOKEN={TOKEN}", "-e", f"FAKE_HOST={host}",
            self.tag,
        )
        fake = self.cidfile.read_text()
        port = client("port", fake, "8443/tcp").splitlines()[0].rsplit(":", 1)[1]
        ready_by = time.monotonic() + READY
        while not (
            '"ready"' in client("logs", fake)
            and call(["docker", "exec", fake, "test", "-f", "/tmp/fake/ca.pem"]).returncode == 0
        ):
            if time.monotonic() > ready_by:
                raise Failed(f"the fake model is not ready after {READY} s")
            time.sleep(0.5)
        client("cp", f"{fake}:/tmp/fake/ca.pem", str(self.work / "ca.pem"))
        return f"https://{host}:{port}"

    def jobs(self) -> list[str]:
        """The jobs of the store, which only this script's `candler run` writes to."""
        jobs = self.store / "jobs"
        return sorted(entry.name for entry in jobs.iterdir()) if jobs.is_dir() else []

    def run_job(self, endpoint: str) -> str:
        config = self.work / "config" / "candler"
        config.mkdir(parents=True)
        ca = json.dumps(str(self.work / "ca.pem"))
        (config / "config.toml").write_text(f"[gateway]\nupstream_ca = {ca}\n")
        (self.work / "env.lock").write_text("")
        (self.work / "experiment.toml").write_text(
            EXPERIMENT.format(secret=SECRET, endpoint=endpoint, model=MODEL)
        )
        started = self.candler_out(
            "run", "experiment.toml",
            "--set", "isolation.build.lock=env.lock",
            "--set", f"model.token_secret={SECRET}",
        )
        job = json.loads(started)["job"]
        self.candler_out("watch", job)
        return job

    def check(self, job: str, commit: str | None) -> str:
        """Reads the job's result through the binary; the run's key."""
        seen = json.loads(self.candler_out("inspect", job))
        if seen["state"] != "ended (completed)" or len(seen["runs"]) != 1:
            raise Failed(f"the job did not complete with one run: {seen}")
        key = seen["runs"][0]["key"]
        run = json.loads(self.candler_out("inspect", key))
        if run["sealed"] is not True:
            raise Failed(f"the run is not sealed: {run}")
        ended_by = run["measured"].get("run.ended_by")
        status = run["measured"].get("run.exit")
        integrity = run.get("integrity")
        if ended_by != {"kind": "completed"} or status != 0 or integrity != {"kind": "valid"}:
            raise Failed(
                f"the run did not succeed: ended_by {ended_by}, exit {status}, "
                f"integrity {integrity}"
            )
        recorded = run["provenance"].get("provenance.eval_infra.commit")
        dirty = run["provenance"].get("provenance.eval_infra.dirty")
        if not re.fullmatch("[0-9a-f]{40}", str(recorded)) or dirty is not False:
            raise Failed(f"the binary records no clean build: commit {recorded}, dirty {dirty}")
        if commit is not None and recorded != commit:
            raise Failed(f"the binary records commit {recorded}, not {commit}")
        fake = self.cidfile.read_text()
        asked = [
            json.loads(line)
            for line in client("exec", fake, "cat", "/tmp/fake/records.jsonl").splitlines()
        ]
        if not any(
            r["uri"].startswith("/v1/messages") and r["model"] == MODEL and r["authentic"]
            for r in asked
        ):
            raise Failed(f"the fake model got no authenticated request for {MODEL}")
        for kind in (["ps", "-aq"], ["network", "ls", "-q"]):
            left = client(*kind, "--filter", f"label=candler.job={job}")
            if left:
                raise Failed(f"the job left {kind[0]} {left} behind")
        return key

    def logs(self) -> str:
        texts = []
        for job in self.jobs():
            for name in ("events.jsonl", "supervisor.log", "refusal.json"):
                file = self.store / "jobs" / job / name
                if file.is_file():
                    texts.append(f"--- {job}/{name}\n{file.read_text(errors='replace')}")
        if self.cidfile.is_file():
            try:
                out = call(["docker", "logs", self.cidfile.read_text()])
                texts.append(f"--- fake model\n{out.stdout}{out.stderr}")
            except (Failed, OSError) as error:
                texts.append(f"--- fake model\n{error}")
        return "\n".join(texts)

    def clean_up(self) -> list[str]:
        """Removes what is this script's own, going on after a failure; what it could not do."""
        left = []

        def attempt(*command: str, **kwargs) -> str:
            try:
                return must(list(command), **kwargs)
            except (Failed, OSError) as error:
                left.append(str(error))
                return ""

        for job in self.jobs():
            # Stops a job that still runs. An ended job makes `kill` exit non-zero.
            try:
                call([str(self.candler), "kill", job, "-y"], cwd=self.work, env=self.env)
            except (Failed, OSError) as error:
                left.append(str(error))
            label = f"label=candler.job={job}"
            for found in attempt("docker", "ps", "-aq", "--filter", label).split():
                attempt("docker", "rm", "-f", "-v", found)
            for found in attempt("docker", "network", "ls", "-q", "--filter", label).split():
                attempt("docker", "network", "rm", found)
        if self.cidfile.is_file() and self.cidfile.read_text():
            attempt("docker", "rm", "-f", "-v", self.cidfile.read_text())
        if attempt("docker", "image", "ls", "-q", self.tag):
            attempt("docker", "image", "rm", self.tag)
        return left


def interrupted(number, _frame):
    raise KeyboardInterrupt(signal.Signals(number).name)


def main() -> int:
    global deadline
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--candler", type=Path, required=True, help="the installed binary")
    parser.add_argument("--fakemodel", type=Path, required=True, help="the fake model's context")
    parser.add_argument("--work", type=Path, help="a new or empty directory, kept afterwards")
    parser.add_argument("--commit", help="the commit the binary must record")
    args = parser.parse_args()
    for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(number, interrupted)
    work = args.work or Path(tempfile.mkdtemp(prefix="candler-installed-"))
    work.mkdir(parents=True, exist_ok=True)
    work = work.resolve()
    smoke = None
    status = 1
    started = time.monotonic()
    deadline = started + WORK
    try:
        if any(work.iterdir()):
            raise Failed(f"{work} is not empty")
        smoke = Smoke(args.candler.resolve(), args.fakemodel.resolve(), work)
        endpoint = smoke.start_fake()
        job = smoke.run_job(endpoint)
        key = smoke.check(job, args.commit)
        status = 0
        print(f"passed: job {job} sealed run {key} in {time.monotonic() - started:.0f} s")
    except (Failed, OSError, KeyError, ValueError, KeyboardInterrupt) as error:
        print(f"smoke_installed: {type(error).__name__}: {error}", file=sys.stderr)
    finally:
        for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
            signal.signal(number, signal.SIG_IGN)
        deadline = time.monotonic() + CLEAN_UP
        try:
            if smoke is not None:
                if status:
                    print(smoke.logs(), file=sys.stderr)
                for failure in smoke.clean_up():
                    print(f"smoke_installed: left behind: {failure}", file=sys.stderr)
                    status = 1
        finally:
            if args.work is None:
                shutil.rmtree(work, ignore_errors=True)
    return status


if __name__ == "__main__":
    sys.exit(main())
