#!/usr/bin/env bash
# Development checkout only. Running this script explicitly approves the fixed local test recipe.
set -eu
umask 077
cd -- "$(dirname -- "$0")/.."
if [ "$#" -ne 2 ]; then
    printf '%s\n' 'Usage: bash scripts/pilot-check.sh "checkpoint note" "next action"' >&2
    exit 2
fi
if [ -n "$(git status --porcelain)" ]; then
    printf '%s\n' 'FAIL stage=preflight (working tree not clean)' >&2
    exit 1
fi
if [ "$(git branch --show-current)" != main ]; then
    printf '%s\n' 'FAIL stage=preflight (main branch required)' >&2
    exit 1
fi
logdir=$(mktemp -d "${TMPDIR:-/tmp}/handoff-pilot.XXXXXXXX")
log="$logdir/check.log"
stage=preflight
fail() {
    code=$?
    printf 'FAIL stage=%s exit=%s; private log: %s\n' "$stage" "$code" "$log" >&2
    exit "$code"
}
trap fail ERR
set -E
step() {
    stage=$1
    shift
    printf '\n=== %s ===\n' "$stage" >> "$log"
    "$@" >> "$log" 2>&1
}
step sync git pull --ff-only
revision=$(git rev-parse HEAD)
step build cargo test --offline --locked
step install cargo install --path . --locked --offline
step checkpoint handoff checkpoint "$1" "$2"
step regression handoff run-check --approve
step audit handoff audit
step verify handoff verify
stage=projection
handoff docs > "$logdir/status.md" 2>>"$log"
step projection-check handoff docs --check "$logdir/status.md"
stage=final-revision
if [ "$(git rev-parse HEAD)" != "$revision" ] || [ -n "$(git status --porcelain)" ]; then
    printf '%s\n' 'Source changed during validation' >> "$log"
    false
fi
printf 'PASS commit=%s tests=pass install=pass journal=pass revision=match docs=pass\n' "$revision" > "$logdir/receipt.txt"
cat "$logdir/receipt.txt"
printf 'Private log and generated status: %s\n' "$logdir"
