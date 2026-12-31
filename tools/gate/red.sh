#!/usr/bin/env bash
set -euo pipefail
for workflow in ci.yml rules.yml go-truth.yml; do
    runs=$(gh api "repos/${GITHUB_REPOSITORY:?}/actions/workflows/$workflow/runs?branch=master&status=completed&per_page=30")
    jq -r '[.workflow_runs[] | select(.event != "pull_request" and .conclusion != "cancelled" and .conclusion != "skipped")][0]
        | select(. != null and .conclusion != "success") | .html_url' <<<"$runs"
done
