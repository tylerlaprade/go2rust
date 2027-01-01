#!/usr/bin/env bash
set -euo pipefail
commit=$1 repo="repos/${GITHUB_REPOSITORY:?}" run="${GITHUB_SERVER_URL:?}/$GITHUB_REPOSITORY/actions/runs/${GITHUB_RUN_ID:?}"
here=$(cd "$(dirname "$0")" && pwd)
workflows=(rules.yml go-truth.yml release.yml slow-checks.yml)
longer='^\+ +(paths: +- "[^!"]+"|tools/rules_fixtures\.sh +[A-Za-z0-9_/]+)$'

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
        red=$("$here/red.sh" "${workflows[@]}")
        [[ -z "$red" ]] || why+=("would land while master fails")
        [[ "${GITHUB_RUN_ATTEMPT:?}" == 1 ]] || why+=("was judged more than once")
        git fetch -q --no-tags --depth=1 --filter=blob:none origin "${BEFORE:?}" "$commit"
        echo '*.yml diff=lists' > "${RUNNER_TEMP:?}/attributes"
        changes=$(git -c core.attributesFile="$RUNNER_TEMP/attributes" -c diff.lists.textconv="awk -f '$here/lists.awk'" \
            diff --no-ext-diff --no-renames -U0 "$BEFORE" "$commit" -- .github/actions "${workflows[@]/#/.github/workflows/}" |
            sed -En "/^(---|\+\+\+) /d; \\#$longer#d; /^[-+]/p")
        [[ -z "$changes" ]] || why+=("changes master's checks")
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
