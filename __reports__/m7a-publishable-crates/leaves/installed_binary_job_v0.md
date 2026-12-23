# Installed binary job

`scripts/install_packaged.py` installs `candler` from the packed crates, `scripts/smoke_installed.py`
runs one fake-model job with it, and `ci.yml` does the first in `package` and the second in
`installed`, which checks out nothing and which `release` needs. Measured on macOS, Docker Desktop
29.9.2, arm64. The CI jobs have not run yet.

## Seen red, then green

With the seven `gateway/` entries taken out of the embedded table of the unpacked `candler-core`,
the script exits 1. `candler run` refused with `candler.internal`:

```
`run` failed: <store>/assets/<digest>/docker/gateway: No such file or directory (os error 2)
```

With the table whole, it passes from a directory outside the repository, on the binary alone with
the fake model's context.

With the fake model answering `stop_reason: "max_tokens"`, the job completes and its run is sealed,
and a check of those two alone passed. The script also requires the run to have ended `completed`,
exited 0 and have valid integrity, and then says:

```
the run did not succeed: ended_by {'kind': 'agent_error', 'reason': 'api_error'}, exit 1, integrity {'kind': 'valid'}
```

Also exercised: a wrong `--commit` fails after the job with its logs; Ctrl-C during a run ends the
job `killed` and leaves no container, network or fake model image; with the work deadline cut to
4 s the script reports the call it was in (`candler watch ...: not done after 2 s`).

The script removes what is its own. The `candler-*` images stay, as after any `candler run`: they
are a cache named by content, shared with every job on the machine. Its waits draw from one
deadline for the work, 1440 s, and one for the clean-up, 240 s, under the 30 minutes of
`installed`.

## Timings on this machine

| Step | Time |
|:--|:--|
| Dry run, repeated on unchanged crates | 21 s |
| Install, sccache and the dry run's target dir | 64 s, 94 s after a new commit |
| Install, empty target dir, no sccache | 64 s |
| Script, every image present | 8 to 10 s |
| Script, new base and gateway tags over cached layers | 20 to 23 s |

Building the images from nothing was not measured: it would have meant pruning the shared build
cache. `installed` does it on every run; no image is cached for it. What the two jobs add in CI is
to be read from their first run. The `package` limit went from 15 to 25 minutes.

## What the installed binary records about its build

A run it seals has `provenance.eval_infra` with the tag `v0.25.1`, the commit of the packaged
`.cargo_vcs_info.json` and `dirty: false`, and no distance from the tag. `candler --version` prints
only `candler 0.25.1`, so the commit is read from a run.

## What surprised

- `cargo install --locked` accepts the five `--config` patches, although the packaged `Cargo.lock`
  names the siblings with registry sources and checksums. Every other crate built at its locked
  version.
- That lock holds yanked releases, and every `cargo install --locked` warns of them: `serde`,
  `serde_core` and `serde_derive` 1.0.229, and `pin-project-lite` 0.2.17.
- Packed files are all dated 2006, so a second install into one target dir would reuse the first
  build; the script gives the unpacked files the current time.
- One base image build failed at its `COPY --from=ghcr.io/astral-sh/uv` line and did not fail again
  in four later runs. The refusal holds the Dockerfile excerpt and not the line of docker's error,
  so the cause is unknown.
- Under Docker Desktop, two jobs whose `--work` was in the session's directory below `/private/tmp`
  failed with `bind source path does not exist`; the default temporary directory did not.

## About the product

Both read in the code by a second reader; the product is unchanged.

- A `docker build` outlives an interrupted `candler run`: it is started in a process group of its
  own (`crates/candler-core/src/supervise/spawn.rs:620`). Seen here: after Ctrl-C the image was
  tagged once the script had exited.
- Docker children get no `PATH`, only `DOCKER_HOST`, `DOCKER_CONTEXT` and `HOME`
  (`crates/candler-core/src/isolation/docker.rs:36`, `supervise/spawn.rs:617`). Whether a pull that
  needs a credential helper fails for it was not reproduced.
