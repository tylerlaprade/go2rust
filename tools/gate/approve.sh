#!/usr/bin/env bash
set -euo pipefail
commit=$1 session=$2 repo="repos/${GITHUB_REPOSITORY:?}"
[[ "$commit" =~ ^[0-9a-f]{40}$ ]] || { echo "Give the full ID of the commit" >&2; exit 1; }
[[ "$session" =~ ^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$ ]] || { echo "Give the full ID of the session" >&2; exit 1; }
run=$(gh api "$repo/commits/$commit/status" | jq -r '.statuses[] | select(.context == "gate" and .state == "pending") | .target_url')
[[ -n "$run" ]] || { echo "$commit has no Gate result that waits for a yes" >&2; exit 1; }
compared=$(gh api "$repo/compare/master...$commit")
jq -e '.behind_by == 0' <<<"$compared" >/dev/null || { echo "Master has moved, so $commit can no longer land. Approve the commit that replaces it" >&2; exit 1; }
authors=$(jq -r '.commits[] | [.sha, (.commit.message | scan("(?m)^Agent-Session-Id: *([0-9a-f-]{36}) *$")[])] | join(" ")' <<<"$compared")
[[ -n "$authors" ]] || { echo "$commit adds nothing to master" >&2; exit 1; }
while read -r written by; do
    [[ -n "$by" ]] || { echo "$written names no session that wrote it, in an Agent-Session-Id line" >&2; exit 1; }
    [[ " $by " != *" $session "* ]] || { echo "$session wrote $written, so someone else must read it" >&2; exit 1; }
done <<<"$authors"
gh api "$repo/statuses/$commit" -f context=gate -f state=success -f target_url="$run" -f description="Approved by session $session"
