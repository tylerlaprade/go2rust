from __future__ import annotations

import json
import os
import subprocess
import sys
from datetime import UTC, datetime, timedelta

WORKFLOW = "slow-checks.yml"
REPORT = "report"
MONTH = timedelta(days=30)
BROKEN = ("failure", "timed_out")


def github(path: str) -> dict:
    command = ["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/{path}"]
    return json.loads(
        subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout
    )


def broken_checks(jobs: list[dict]) -> set[str]:
    return {
        job["name"]
        for job in jobs
        if job["name"] != REPORT and job["conclusion"] in BROKEN
    }


def times_broken(check: str, newest_first: list[set[str]]) -> int:
    runs = [check in broken for broken in newest_first]
    return sum(
        now and not before for now, before in zip(runs, [*runs[1:], False], strict=True)
    )


def report(
    newest_first: list[set[str]], compared: str | None, landed: list[str]
) -> str:
    failed = sorted(newest_first[0])
    said = [f"Failed: {', '.join(failed)}."]
    for check in failed:
        times = times_broken(check, newest_first)
        if times > 1:
            said.append(
                f"{check} broke {times} separate times in {MONTH.days} days, so it goes back into the gate, before the landing."
            )
    if compared is None:
        said.append("The slow checks have never all passed on master.")
    else:
        said.append(
            f"{len(landed)} landed since they all passed, all at {compared}, oldest first: {'; '.join(landed)}"
        )
    return " ".join(said)


def main(this_run: int) -> None:
    def jobs_of(run: int) -> set[str]:
        return broken_checks(github(f"runs/{run}/jobs?per_page=100")["jobs"])

    runs = f"workflows/{WORKFLOW}/runs?branch=master&per_page=100"
    since = f"{datetime.now(UTC) - MONTH:%Y-%m-%d}"
    earlier = [
        run
        for run in github(f"{runs}&status=completed&created=>={since}")["workflow_runs"]
        if run["id"] < this_run and run["conclusion"] in ("success", *BROKEN)
    ]
    newest_first = [jobs_of(this_run)] + [
        set() if run["conclusion"] == "success" else jobs_of(run["id"])
        for run in earlier
    ]
    green = github(f"{runs}&status=success")["workflow_runs"]
    compared = None
    landed = []
    if green:
        passed = green[0]["head_sha"]
        compared = f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/compare/{passed[:9]}...{os.environ['GITHUB_SHA'][:9]}"
        log = ["git", "log", "--reverse", "--format=%h %s", f"{passed}..HEAD"]
        landed = subprocess.run(
            log, check=True, stdout=subprocess.PIPE, text=True
        ).stdout.splitlines()
    said = report(newest_first, compared, landed).replace("%", "%25")
    print(f"::error::{said}")
    sys.exit(1)


if __name__ == "__main__":
    main(int(sys.argv[1]))
