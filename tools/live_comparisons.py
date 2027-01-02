import argparse
import json
import os
import subprocess
import sys
import tempfile
from collections.abc import Iterable
from datetime import UTC, date, datetime
from pathlib import Path
from typing import Any

REPO = Path(__file__).resolve().parent.parent
RECORD = "last-live-comparisons"
RECORDED_BRANCH = "master"
LONGEST = 14


def fixtures(tests: Path) -> set[str]:
    return {
        output.parent.name
        for pattern in ("*/expected_output.txt", "XFAIL/*/expected_output.txt")
        for output in tests.glob(pattern)
        if (output.parent / "main.go").exists()
    }


def updated(
    before: dict[str, str], every: set[str], compared: Iterable[str], today: date
) -> dict[str, str]:
    now = today.isoformat()
    return {name: before.get(name, now) for name in sorted(every)} | {
        name: now for name in compared if name in every
    }


def overdue(record: dict[str, str], today: date) -> list[str]:
    return [
        f"{name} was last compared with live Go on Windows on {day}"
        for name, day in sorted(record.items())
        if (today - date.fromisoformat(day)).days > LONGEST
    ]


def gh(*arguments: str) -> str:
    return subprocess.run(
        ["gh", *arguments], check=True, text=True, stdout=subprocess.PIPE
    ).stdout


def newest_run(artifacts: list[dict[str, Any]]) -> int:
    runs = [
        artifact["workflow_run"]["id"]
        for artifact in sorted(
            artifacts, key=lambda one: one["created_at"], reverse=True
        )
        if not artifact["expired"]
        and artifact["workflow_run"]["head_branch"] == RECORDED_BRANCH
    ]
    if not runs:
        sys.exit(f"{RECORDED_BRANCH} has no earlier record: start one with --start")
    return runs[0]


def last_record() -> dict[str, str]:
    repository = os.environ["GITHUB_REPOSITORY"]
    listed = json.loads(
        gh("api", f"repos/{repository}/actions/artifacts?name={RECORD}&per_page=100")
    )
    run = newest_run(listed["artifacts"])
    with tempfile.TemporaryDirectory() as folder:
        gh("run", "download", str(run), "-n", RECORD, "-D", folder)
        return json.loads((Path(folder) / "record.json").read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--start", action="store_true", help="begin a new record")
    parser.add_argument("--write", type=Path, required=True)
    parser.add_argument("lists", nargs="*", type=Path)
    asked = parser.parse_args()
    today = datetime.now(UTC).date()
    compared = {
        name
        for listing in asked.lists
        for name in listing.read_text(encoding="utf-8").split()
    }
    before = {} if asked.start else last_record()
    record = updated(before, fixtures(REPO / "tests"), compared, today)
    asked.write.write_text(json.dumps(record, indent=1) + "\n", encoding="utf-8")
    print(f"{len(compared)} of {len(record)} fixtures compared with live Go today")
    late = overdue(record, today)
    print("\n".join(late))
    return 1 if late else 0


if __name__ == "__main__":
    sys.exit(main())
