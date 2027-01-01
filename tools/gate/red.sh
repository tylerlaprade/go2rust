#!/usr/bin/env bash
set -euo pipefail
actions="repos/${GITHUB_REPOSITORY:?}/actions"
for workflow in rules.yml go-truth.yml release.yml slow-checks.yml; do
    runs=$(gh api "$actions/workflows/$workflow/runs?branch=master&status=completed&per_page=30" \
        --jq '.workflow_runs[] | select(.event != "pull_request" and .conclusion != "skipped") | "\(.id) \(.conclusion) \(.html_url)"')
    [[ -n "$runs" ]] || continue
    while read -r id conclusion url; do
        case "$conclusion" in
            success) break ;;
            cancelled)
                jobs=$(gh api "$actions/runs/$id/jobs?per_page=1" --jq .total_count)
                [[ "$jobs" != 0 ]] || continue
                ;;
            failure | timed_out | startup_failure | action_required | neutral | stale) ;;
            *)
                echo "$url ended as '$conclusion', which this doesn't know" >&2
                exit 1
                ;;
        esac
        echo "$url"
        break
    done <<<"$runs"
done
