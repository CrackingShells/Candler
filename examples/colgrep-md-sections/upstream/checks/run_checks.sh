#!/bin/sh
# Reproduce. WT = scratch worktrees (git worktree add --detach <path> <sha>) of c6c091d (base) and b4d9494 (branch).
# In each: copy harness/md_checks.rs to colgrep/examples/ and append '[dev-dependencies.sha2]\nversion = "0.10"' to colgrep/Cargo.toml.
set -e
W=<worktrees>/next-plaid; K=${K:-/tmp/md-checks}; mkdir -p $K
export CARGO_TARGET_DIR=$W/target CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
python3 -I list_corpus.py > $K/list.tsv 2> $K/repos.txt
for d in base branch; do (cd $W/dump-$d && cargo build --offline --release -j 4 -p colgrep --example md_checks && cp $W/target/release/examples/md_checks $K/md_checks_$d); done
$K/md_checks_base   dump <src> $K/list.tsv $K/base.jsonl &
$K/md_checks_branch dump <src> $K/list.tsv $K/branch.jsonl &
wait
python3 -I compare.py $K/base.jsonl $K/branch.jsonl x
$K/md_checks_branch check <src> $K/list.tsv $K/check_corpus.json
for s in 1 3 5 7; do $K/md_checks_branch fuzz $s 1500; done
unset CARGO_PROFILE_RELEASE_LTO CARGO_PROFILE_RELEASE_CODEGEN_UNITS
for d in branch base; do (cd $W/dump-$d && cargo test --offline -p colgrep -j 4); done
