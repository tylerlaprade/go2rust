import json
import re
import subprocess
import sys

ISSUE = "golang/go/issues/81238"
WORKAROUND = "GO2RUST_NATIVE_GO"
FIXED_IN: str | None = None


def numbers(version: str) -> tuple[int, ...]:
    found = re.match(r"go(\d+)\.(\d+)(?:\.(\d+))?", version)
    if found is None:
        sys.exit(f"{version} is not a Go release")
    return tuple(int(part or 0) for part in found.groups())


def problem(state: str, ours: str, fixed_in: str | None) -> str:
    if fixed_in is not None:
        if numbers(ours) >= numbers(fixed_in):
            return f"{ours} has the fix: compare with it everywhere and remove {WORKAROUND}"
        return ""
    if state != "open":
        return f"{ISSUE} is {state}: set FIXED_IN to the first release with the fix"
    return ""


def printed(*command: str) -> str:
    return subprocess.run(
        command, check=True, text=True, stdout=subprocess.PIPE
    ).stdout.strip()


def main() -> int:
    state = json.loads(printed("gh", "api", f"repos/{ISSUE}"))["state"]
    ours = printed("go", "env", "GOVERSION")
    found = problem(state, ours, FIXED_IN)
    print(found or f"{ISSUE} is {state}, and {ours} still needs {WORKAROUND}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
