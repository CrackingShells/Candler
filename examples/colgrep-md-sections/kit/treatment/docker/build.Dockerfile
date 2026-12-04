# Builds the colgrep CLI (release, default features: the upstream release recipe for
# aarch64-unknown-linux-gnu) from a `git archive` of one next-plaid commit.
#   docker build --platform linux/arm64 -f build.Dockerfile --output type=local,dest=<out> <src-dir>
# Stage `runner` (`--target runner -t colgrep-study-runner`) is the minimal image the binaries
# run in: debian:stable-slim plus ca-certificates, without which the model download fails TLS.
# Cargo registry and target live in BuildKit cache mounts named colgrep-study-cargo-*.
FROM rust:1-bookworm AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends libssl-dev pkg-config cmake \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
ENV CARGO_BUILD_JOBS=4
RUN --mount=type=cache,id=colgrep-study-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=colgrep-study-cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=colgrep-study-cargo-target,target=/src/target \
    cargo build --release --locked -p colgrep \
 && install -D target/release/colgrep /out/colgrep \
 && rustc --version > /out/rustc.txt

FROM debian:stable-slim AS runner
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/*

FROM scratch AS out
COPY --from=build /out/ /
