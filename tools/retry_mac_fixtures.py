from __future__ import annotations

import json
import os
import subprocess
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

LAST_ATTEMPT = 3
VERDICT = "verdict"
NO_RUNNER = (
    "The job was not acquired by Runner of type hosted even after multiple attempts"
)
WAITED_A_DAY = "The job has exceeded the maximum execution time while awaiting a runner for 24h0m0s"


def github(path: str, *, post: dict | None = None) -> dict | list | None:
    command = ["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"]
    if post is not None:
        command.extend(["--method", "POST"])
        for name, value in post.items():
            command.extend(["-f", f"{name}={value}"])
    result = subprocess.run(command, check=True, stdout=subprocess.PIPE)
    return None if post is not None else json.loads(result.stdout)


def never_got_a_machine(api: Callable, job: dict, reasons: tuple[str, ...]) -> bool:
    if job["conclusion"] != "cancelled" or job["runner_id"] != 0 or job["steps"] != []:
        return False
    notes = api(f"check-runs/{job['id']}/annotations")
    errors = {n["message"] for n in notes if n["annotation_level"] == "failure"}
    return len(errors) == 1 and errors <= set(reasons)


def retry(api: Callable, run: int, attempt: int) -> None:
    path = f"actions/runs/{run}"
    current = api(path)
    if current["run_attempt"] != attempt or current["conclusion"] != "cancelled":
        return
    jobs = api(f"{path}/attempts/{attempt}/jobs?per_page=100")["jobs"]
    unpassed = [job for job in jobs if job["conclusion"] not in ("success", "skipped")]
    checks = [job for job in unpassed if job["name"] != VERDICT]
    if any(job["conclusion"] != "cancelled" for job in unpassed):
        names = [job["name"] for job in checks]
        sys.exit(f"Run {run} says it was canceled, but a check failed among {names}")
    if attempt >= LAST_ATTEMPT:
        return
    if checks and all(never_got_a_machine(api, job, (NO_RUNNER,)) for job in checks):
        missing = [job["id"] for job in checks]
        print(f"GitHub assigned no Mac to {missing} in run {run}, attempt {attempt}")
        api(f"{path}/rerun-failed-jobs", post={})


if __name__ == "__main__":
    retry(github, int(sys.argv[1]), int(sys.argv[2]))
