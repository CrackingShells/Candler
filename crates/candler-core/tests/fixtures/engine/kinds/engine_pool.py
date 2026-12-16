"""The kinds of the pool guards: `interval`, `rendezvous`, `stray` and `ok`.

`interval` marks when it ran, so that a guard can tell whether two requests overlapped: it
appends `<pid> start <monotonic>` to the file its `file` param names, sleeps `sleep_s` seconds
(an optional param, 0.5 by default), then appends `<pid> end <monotonic>`. `rendezvous`
appends `<pid> start` to the file its `file` param names, pauses `hold_s` seconds (its own dwell,
so that a second request admitted by the pool has time to start), waits until the file holds as
many `start` lines as its `peers` param says, then appends `<pid> end`: it ends only once `peers`
requests are running at the same time, and with one peer it runs alone. `stray` leaves a
process behind that ignores SIGTERM and has a session of its own, appends its pid to the file its
`pidfile` param names and passes.
"""

import os
import subprocess
import time

from synthetic_plugin import ok

NAME = "pool"
VERSION = "0.1.0"

DEFAULT_SLEEP_S = 0.5

# A limit on a hang: a rendezvous that nobody joins fails the request instead of holding the guard.
RENDEZVOUS_LIMIT_S = 60.0


def _mark(path, what):
    with open(path, "a") as handle:
        handle.write(f"{os.getpid()} {what} {time.monotonic():.6f}\n")


def interval(params, context, prior):
    path = params["file"]
    _mark(path, "start")
    time.sleep(float(params.get("sleep_s", DEFAULT_SLEEP_S)))
    _mark(path, "end")
    return {"status": "pass"}


def rendezvous(params, context, prior):
    path = params["file"]
    peers = int(params["peers"])
    with open(path, "a") as handle:
        handle.write(f"{os.getpid()} start\n")
    time.sleep(float(params.get("hold_s", 0)))
    deadline = time.monotonic() + RENDEZVOUS_LIMIT_S
    while True:
        with open(path) as handle:
            started = sum(1 for line in handle if line.endswith(" start\n"))
        if started >= peers:
            break
        if time.monotonic() > deadline:
            raise RuntimeError(f"{started} of {peers} peers started")
        time.sleep(0.02)
    with open(path, "a") as handle:
        handle.write(f"{os.getpid()} end\n")
    return {"status": "pass"}


def stray(params, context, prior):
    child = subprocess.Popen(
        ["sh", "-c", 'trap "" TERM; sleep 300'],
        start_new_session=True,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    with open(params["pidfile"], "a") as handle:
        handle.write(f"{child.pid}\n")
    return {"status": "pass"}


KINDS = {"ok": ok, "interval": interval, "rendezvous": rendezvous, "stray": stray}
