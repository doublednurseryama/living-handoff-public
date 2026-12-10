#!/usr/bin/env bash
# Explicit opt-in, metadata only. No automatic upload or credential handling.
set -euo pipefail
umask 077
if [[ $# != 2 ]]; then
    echo 'Usage: bash scripts/publish-receipt.sh OWNER/PRIVATE-REPO /path/to/receipt.txt' >&2
    exit 2
fi
repo=$1
[[ "$repo" =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || { echo 'Invalid repository' >&2; exit 2; }
command -v gh >/dev/null || { echo 'GitHub CLI (gh) required; receipt remains local' >&2; exit 2; }
# Accept only an exact, fixed successful validation receipt, never free text, logs or notes.
[[ -f "$2" && ! -L "$2" ]] || { echo 'Receipt must be a regular local file' >&2; exit 2; }
[[ $(wc -c < "$2") -le 256 ]] || { echo 'Receipt too large' >&2; exit 2; }
line=$(cat -- "$2")
pattern='^PASS commit=([0-9a-f]{40}|[0-9a-f]{64}) tests=pass install=pass journal=pass revision=match docs=pass$'
[[ "$line" =~ $pattern ]] || { echo 'Invalid receipt format' >&2; exit 2; }
commit=${BASH_REMATCH[1]}
# Refuse extra bytes, blank lines, NULs or arbitrary content; reconstruct allowed metadata.
printf '%s\n' "$line" | cmp -s - "$2" || { echo 'Unexpected receipt bytes' >&2; exit 2; }
# Target must be private and use its canonical name. Fail closed on API errors.
meta=$(gh api --hostname github.com "repos/$repo" --jq '[.full_name,.visibility,.default_branch] | @tsv')
IFS=$'\t' read -r canonical visibility branch <<< "$meta"
[[ "$canonical" == "$repo" && "$visibility" == private && -n "$branch" ]] || { echo 'Destination not verified private' >&2; exit 2; }
# Content-addressed path: retries of identical receipts do not create duplicates.
digest=$(printf '%s\n' "$line" | sha256sum | cut -d' ' -f1)
path="docs/living-handoff/receipts/$commit-$digest.txt"
payload=$(printf '%s\n' "$line" | base64 -w0)
endpoint="repos/$repo/contents/$path"
if existing=$(gh api --hostname github.com -X GET "$endpoint" -f ref="$branch" --jq '.content' 2>/dev/null); then
    [[ $(printf '%s' "$existing" | tr -d '\n\r') == "$payload" ]] || { echo 'Receipt conflict; no overwrite' >&2; exit 1; }
else
    gh api --hostname github.com -X PUT "$endpoint" -f message="Record Living Handoff validation receipt" -f content="$payload" -f branch="$branch" --silent
fi
# Verify exact remote bytes after upload, not just HTTP success.
existing=$(gh api --hostname github.com -X GET "$endpoint" -f ref="$branch" --jq '.content')
[[ $(printf '%s' "$existing" | tr -d '\n\r') == "$payload" ]] || { echo 'Remote receipt verification failed' >&2; exit 1; }
printf 'RECEIPT VERIFIED %s %s\n' "$repo" "$path"
