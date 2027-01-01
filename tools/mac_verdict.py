from __future__ import annotations

import os
import sys
import time
from datetime import datetime, timedelta
from typing import TYPE_CHECKING

from retry_mac_fixtures import (
    NO_RUNNER,
    VERDICT,
    WAITED_A_DAY,
    github,
    never_got_a_machine,
)

if TYPE_CHECKING:
    from collections.abc import Callable

WITHOUT_A_FULL_RESULT = timedelta(days=14)


def sort_jobs(api: Callable, jobs: list[dict]) -> tuple[list, list]:
    failed, unchecked = [], []
    for job in jobs:
        if job["name"] == VERDICT or job["conclusion"] in ("success", "skipped"):
            continue
        missing = never_got_a_machine(api, job, (NO_RUNNER, WAITED_A_DAY))
        (unchecked if missing else failed).append(job["name"])
    return failed, unchecked


def verdict(failed: list[str], unchecked: list[str]) -> tuple[str, str]:
    if failed:
        return "failure", "Failed: " + ", ".join(failed)
    if unchecked:
        return "pending", "Not checked, no Mac came: " + ", ".join(unchecked)
    return "success", "Every Mac check passed"


def overdue(api: Callable, run: dict) -> str | None:
    scheduled = f"actions/workflows/{run['workflow_id']}/runs?event=schedule&per_page=1"
    if run["event"] != "schedule":
        return None
    started = datetime.fromisoformat(run["created_at"])
    limit = started - WITHOUT_A_FULL_RESULT
    before = api(f"{scheduled}&created=<{limit:%Y-%m-%dT%H:%M:%SZ}")["workflow_runs"]
    since = f"{scheduled}&status=success&created=>={limit:%Y-%m-%dT%H:%M:%SZ}"
    if not before or api(since)["workflow_runs"]:
        return None
    return f"No full result in {WITHOUT_A_FULL_RESULT.days} days"


if __name__ == "__main__":
    run, attempt, context = sys.argv[1:]
    path = f"actions/runs/{run}"
    jobs = github(f"{path}/attempts/{attempt}/jobs?per_page=100")["jobs"]
    state, words = verdict(*sort_jobs(github, jobs))
    if state == "pending" and (late := overdue(github, github(path))):
        state, words = "failure", f"{late}. {words}"
    print(state, words)
    if os.environ["GITHUB_EVENT_NAME"] != "pull_request":
        github(
            f"statuses/{os.environ['GITHUB_SHA']}",
            post={
                "context": context,
                "state": state,
                "description": words[:140],
                "target_url": f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/{path}",
            },
        )
    if state == "failure":
        sys.exit(1)
    if state == "pending":
        github(f"{path}/cancel", post={})
        time.sleep(300)
        sys.exit("The run did not stop after it was canceled")
