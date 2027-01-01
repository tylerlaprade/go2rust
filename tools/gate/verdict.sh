#!/usr/bin/env bash
set -euo pipefail
commit=$1 repo="repos/${GITHUB_REPOSITORY:?}" run="${GITHUB_SERVER_URL:?}/$GITHUB_REPOSITORY/actions/runs/${GITHUB_RUN_ID:?}"
here=$(dirname "$0")
growth="makes a program larger"

change() {
    base=$(git merge-base HEAD "$1")
    message=$(git log --format=%B "$base..$1")
    patch=$(git diff --no-ext-diff --no-renames "$base" "$1" | git patch-id --verbatim | cut -d ' ' -f 1)
}

earlier_yes() {
    local wanted approvals approved by asked landed
    git fetch -q --no-tags --depth=2147483647 --filter=blob:none origin "$commit"
    change "$commit"
    wanted="$message $patch"
    approvals=$(gh api "$repo/actions/workflows/approve.yml/runs?branch=master&event=workflow_dispatch&status=success&per_page=50" \
        --jq '.workflow_runs[].display_title | capture("^Approve (?<commit>[0-9a-f]{40}) by (?<session>[0-9a-f-]{36})$") | .commit + " " + .session')
    while read -r approved by; do
        [[ -n "$approved" ]] || continue
        asked=$(gh api "$repo/commits/$approved/statuses?per_page=100" \
            --jq "[.[] | select(.context == \"gate\") | .description] | if .[0] == \"Approved by session $by\" then .[1] else \"\" end")
        [[ "$asked" == *"$growth"* ]] || continue
        git fetch -q --no-tags --filter=blob:none origin "$approved" || continue
        change "$approved"
        landed=$(git log --format=%B "$base..HEAD")
        if [[ "$landed" != *"$message"* && "$message $patch" == "$wanted" ]]; then
            session=$by
            return
        fi
    done <<<"$approvals"
}

case "${PLAN:?}/${SCOPE-}/${RESULT:?}/${REUSED-}" in
    success/docs/success/ | success/code/success/ | success/judge/success/ | success/docs/skipped/true | success/code/skipped/true | success/judge/skipped/true)
        passed=true state=success description=Passed
        ;;
    *) passed=false state=failure description=Refused ;;
esac
why=() red='' session=''
if [[ "$passed/${GITHUB_EVENT_NAME:?}" == true/workflow_dispatch && "$SCOPE" != docs ]]; then
    if [[ "$SCOPE" == judge ]]; then
        why+=("changes the gate")
    else
        red=$("$here/red.sh")
        [[ -z "$red" ]] || why+=("would land while master fails")
        [[ "${GITHUB_RUN_ATTEMPT:?}" == 1 ]] || why+=("was judged more than once")
    fi
    [[ "${LARGER-}" != true ]] || why+=("$growth")
    if (( ${#why[@]} )); then
        if [[ "${why[*]}" == "$growth" ]]; then
            earlier_yes
        fi
        if [[ -n "$session" ]]; then
            description="Passed, and session $session approved the same change on an older master"
        else
            reasons=$(printf '%s, ' "${why[@]}")
            state=pending description="Waits for a yes, because it ${reasons%, }"
        fi
        printf '%s\n' "$description" ${red:+"$red"} | tee -a "${GITHUB_STEP_SUMMARY:?}"
    fi
fi
if [[ "${POST:?}" == true && "$commit" =~ ^[0-9a-f]{40}$ ]]; then
    gh api "$repo/statuses/$commit" -f context=gate -f state="$state" -f description="$description" -f target_url="$run"
fi
[[ "$passed" == true ]]
