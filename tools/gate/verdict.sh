#!/usr/bin/env bash
set -euo pipefail
commit=$1 repo="repos/${GITHUB_REPOSITORY:?}" here=$(dirname "$0")

change() {
    local base
    base=$(git merge-base HEAD "$1") && git log --format=%B "$base..$1" &&
        git diff --no-ext-diff --no-renames "$base" "$1" | git patch-id --verbatim | cut -d ' ' -f 1
}

earlier_yes() {
    local wanted approvals approved session asked base same
    git fetch -q --no-tags --depth=2147483647 --filter=blob:none origin "$commit"
    wanted=$(change "$commit") || return
    approvals=$(gh api "$repo/actions/workflows/approve.yml/runs?branch=master&event=workflow_dispatch&status=success&per_page=50" \
        --jq '.workflow_runs[].display_title | capture("^Approve (?<commit>[0-9a-f]{40}) by (?<session>[0-9a-f-]{36})$") | .commit + " " + .session')
    while read -r approved session; do
        [[ -n "$approved" ]] || continue
        asked=$(gh api "$repo/commits/$approved/statuses?per_page=100" \
            --jq "[.[] | select(.context == \"gate\") | .description] | if .[0] == \"Approved by session $session\" then .[1] else \"\" end")
        [[ "$asked" == *"$larger"* ]] || continue
        git fetch -q --no-tags --filter=blob:none origin "$approved" || continue
        base=$(git merge-base HEAD "$approved") || continue
        [[ "$(git log --format=%B "$base..HEAD")" != *"$(git log --format=%B "$base..$approved")"* ]] || continue
        same=$(change "$approved") || continue
        if [[ "$same" == "$wanted" ]]; then
            echo "$session"
            return
        fi
    done <<<"$approvals"
}

state=failure description=Refused larger="makes a program larger"
case "$PLAN/$SCOPE/$RESULT/$REUSED" in
    success/docs/skipped/ | success/code/success/ | success/judge/success/ | success/code/skipped/true | success/judge/skipped/true)
        state=success description=Passed
        ;;
esac
result=$state why=() red=
if [[ "$result/$GITHUB_EVENT_NAME" == success/workflow_dispatch && "$SCOPE" != docs ]]; then
    if [[ "$SCOPE" == judge ]]; then
        why+=("changes the gate")
    else
        red=$("$here/red.sh")
        [[ -z "$red" ]] || why+=("would land while master fails")
        [[ "$GITHUB_RUN_ATTEMPT" == 1 ]] || why+=("was judged more than once")
    fi
    [[ "$LARGER" != true ]] || why+=("$larger")
    if (( ${#why[@]} )); then
        session=
        [[ "${why[*]}" != "$larger" ]] || session=$(earlier_yes)
        if [[ -n "$session" ]]; then
            description="Passed, and session $session approved the same change on an older master"
        else
            state=pending description="Waits for a yes, because it $(printf '%s, ' "${why[@]}" | sed 's/, $//')"
        fi
        printf '%s\n' "$description" ${red:+"$red"} | tee -a "$GITHUB_STEP_SUMMARY"
    fi
fi
if [[ "$POST" == true && "$commit" =~ ^[0-9a-f]{40}$ ]]; then
    gh api "$repo/statuses/$commit" -f context=gate -f state="$state" -f description="$description" \
        -f target_url="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID"
fi
[[ "$result" == success ]]
