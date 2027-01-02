from __future__ import annotations

import json
import os
import subprocess
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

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
