#!/usr/bin/env bash
set -euo pipefail
commit=$1 repo="repos/${GITHUB_REPOSITORY:?}" run="${GITHUB_SERVER_URL:?}/$GITHUB_REPOSITORY/actions/runs/${GITHUB_RUN_ID:?}"
here=$(dirname "$0")

case "${PLAN:?}/${SCOPE-}/${RESULT:?}/${REUSED-}" in
    success/docs/success/ | success/code/success/ | success/judge/success/ | success/docs/skipped/true | success/code/skipped/true | success/judge/skipped/true)
        passed=true state=success description=Passed
        ;;
    *) passed=false state=failure description=Refused ;;
esac
why=() red=''
if [[ "$passed/${GITHUB_EVENT_NAME:?}" == true/workflow_dispatch && "$SCOPE" != docs ]]; then
    if [[ "$SCOPE" == judge ]]; then
        why+=("changes the gate")
    else
        red=$("$here/red.sh")
        [[ -z "$red" ]] || why+=("would land while master fails")
        [[ "${GITHUB_RUN_ATTEMPT:?}" == 1 ]] || why+=("was judged more than once")
    fi
    [[ "${LARGER-}" != true ]] || why+=("makes a program larger")
    if (( ${#why[@]} )); then
        reasons=$(printf '%s, ' "${why[@]}")
        state=pending description="Waits for a yes, because it ${reasons%, }"
        printf '%s\n' "$description" ${red:+"$red"} | tee -a "${GITHUB_STEP_SUMMARY:?}"
    fi
fi
if [[ "${POST:?}" == true && "$commit" =~ ^[0-9a-f]{40}$ ]]; then
    gh api "$repo/statuses/$commit" -f context=gate -f state="$state" -f description="$description" -f target_url="$run"
fi
[[ "$passed" == true ]]
