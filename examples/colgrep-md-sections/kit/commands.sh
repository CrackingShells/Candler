#!/bin/sh
# The kit's shell steps, one function each. Usage: sh commands.sh <step>
#   check_binaries   both binaries against binaries.json (sha256 on the host, --version in a container)
#   stage_assets     the image colgrep-study-assets:hf (ORT and the encoder, common to both arms)
#   make_treatment   stage the treatment repository and tag colgrep-base and colgrep-with-md-matches
#   evaluate [args]  `candler evaluate suite.toml [args]` after checking what the classifier needs, and stamp the kit commit
# The treatment repository is staged at kit/treatment_repo (git-ignored, 61 MB, rebuilt by this
# step), so the experiment names it by a path that holds in any checkout.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=${TREATMENT_REPO:-$HERE/treatment_repo}
D=$HERE/treatment/docker
ARMS="base:colgrep-base md:colgrep-with-md-matches"

key() { python3 -c "import json,sys;print(json.load(open('$HERE/binaries.json'))['$1']['$2'])"; }

check_binaries() {
  for pair in $ARMS; do
    dir=${pair%%:*}; arm=${pair#*:}
    want=$(key "$arm" sha256); got=$(shasum -a 256 "$D/$dir/colgrep" | cut -d' ' -f1)
    [ "$want" = "$got" ] || { echo "FAIL $arm sha256 want=$want got=$got"; return 1; }
    wantv=$(key "$arm" version)
    gotv=$(docker run --rm --platform linux/arm64 -v "$D/$dir":/b:ro colgrep-study-runner /b/colgrep --version | awk '{print $NF}')
    [ "$wantv" = "$gotv" ] || { echo "FAIL $arm version want=$wantv got=$gotv"; return 1; }
    echo "ok $arm $wantv $got"
  done
}

stage_assets() {  # ORT and the encoder out of the colgrep-study-hf volume, as the image colgrep-study-assets:hf
  docker run --rm --name colgrep-study-hf-copy --platform linux/arm64 -v colgrep-study-hf:/hf:ro colgrep-study-runner \
    tar -C /hf --exclude='*.lock' -c ort hub | docker import --platform linux/arm64 - colgrep-study-assets:hf
}

make_treatment() {
  check_binaries
  docker image inspect colgrep-study-assets:hf >/dev/null 2>&1 || stage_assets
  [ ! -e "$REPO" ] || { echo "$REPO exists: remove it first"; return 1; }
  mkdir -p "$REPO/docker"
  cp -R "$HERE/treatment/.claude" "$REPO/.claude"
  cp -R "$HERE/pool/files" "$REPO/docker/pool"
  # Candler builds from the working-tree Dockerfile, so the tags hold none; fixed dates make the tag commits reproducible
  export GIT_AUTHOR_DATE="2026-12-03T00:00:00Z" GIT_COMMITTER_DATE="2026-12-03T00:00:00Z"
  git -C "$REPO" init -q -b main
  git -C "$REPO" add -A && git -C "$REPO" -c user.name=colgrep-study -c user.email=study@invalid commit -qm "common: skill and pool"
  for pair in $ARMS; do
    dir=${pair%%:*}; arm=${pair#*:}
    gzip -9 -n -c "$D/$dir/colgrep" > "$REPO/docker/colgrep.gz"
    git -C "$REPO" add -A && git -C "$REPO" -c user.name=colgrep-study -c user.email=study@invalid commit -qm "$arm binary"
    git -C "$REPO" tag "$arm"
  done
  git -C "$REPO" diff --name-only colgrep-base colgrep-with-md-matches
}

evaluate() {
  fail() { echo "evaluate: $1" >&2; return 1; }
  RV=$HOME/.claude/skills/using-rivault/scripts
  keyvar=$(python3 "$RV/rv_config.py" var jev) || fail "cannot name the classifier key variable (rv_config.py var jev)"
  eval "keyval=\${$keyvar:-}"
  [ -n "$keyval" ] || fail "the classifier key variable $keyvar is not set in this shell"
  unset keyval
  [ -n "${COLGREP_STUDY_CACHE:-}" ] || fail "COLGREP_STUDY_CACHE is not set"
  [ -f "${SSL_CERT_FILE:-}" ] || fail "SSL_CERT_FILE is not an existing file (uv's own python has no RIKEN CA)"
  [ -n "${CANDLER_STORE:-}" ] || fail "CANDLER_STORE is not set"
  host=$(python3 "$RV/rv_config.py" url base | sed 's#^[a-z]*://##; s#/.*##')
  python3 - "$host" <<'PY' || fail "no TLS reach to the classifier endpoint $host (VPN, or SSL_CERT_FILE lacks its CA)"
import os, socket, ssl, sys
ctx = ssl.create_default_context(cafile=os.environ["SSL_CERT_FILE"])
with socket.create_connection((sys.argv[1], 443), timeout=10) as raw, ctx.wrap_socket(raw, server_hostname=sys.argv[1]):
    pass
PY
  # the plug-ins declare no instrument (the helper takes only a git or editable install), so the kit's commit is stamped here
  commit=$(git -C "$HERE" rev-parse HEAD); dirty=$(git -C "$HERE" status --porcelain -- . | wc -l | tr -d ' ')
  python3 -c "import json,sys,datetime;print(json.dumps({'at':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),'kit_commit':sys.argv[1],'kit_dirty':int(sys.argv[2])>0,'args':sys.argv[3:]}))" "$commit" "$dirty" "$@" >> "${CANDLER_STORE%/}.evaluations.jsonl"
  [ "$dirty" = 0 ] || echo "evaluate: warning: the kit has $dirty uncommitted paths (recorded as dirty)" >&2
  cd "$HERE" && "${CANDLER:-candler}" evaluate suite.toml "$@"
}

"$@"
