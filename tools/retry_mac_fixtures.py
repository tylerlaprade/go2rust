from __future__ import annotations

import json
import os
import subprocess
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

LAST_ATTEMPT = 3
NO_RUNNER = (
    "The job was not acquired by Runner of type hosted even after multiple attempts"
)


def github(path: str, *, post: dict | None = None) -> dict | list | None:
    command = ["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"]
    if post is not None:
        command.extend(["--method", "POST"])
        for name, value in post.items():
            command.extend(["-f", f"{name}={value}"])
    result = subprocess.run(command, check=True, stdout=subprocess.PIPE)
    return None if post is not None else json.loads(result.stdout)


def retry(api: Callable, run: int, attempt: int) -> None:
    if attempt >= LAST_ATTEMPT:
        return
    path = f"actions/runs/{run}"
    current = api(path)
    if current["run_attempt"] != attempt or current["conclusion"] != "failure":
        return
    jobs = api(f"{path}/attempts/{attempt}/jobs")["jobs"]
    missing = []
    for job in jobs:
        if job["conclusion"] in ("success", "skipped"):
            continue
        if (
            job["conclusion"] != "cancelled"
            or job["runner_id"] != 0
            or job["steps"] != []
        ):
            return
        notes = api(f"check-runs/{job['id']}/annotations")
        errors = {n["message"] for n in notes if n["annotation_level"] == "failure"}
        if errors != {NO_RUNNER}:
            return
        missing.append(job["id"])
    if missing:
        print(f"GitHub assigned no Mac to {missing} in run {run}, attempt {attempt}")
        api(f"{path}/rerun-failed-jobs", post={})


if __name__ == "__main__":
    retry(github, int(sys.argv[1]), int(sys.argv[2]))
