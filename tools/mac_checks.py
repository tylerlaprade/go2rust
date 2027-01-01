from __future__ import annotations

import os
import platform
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from retry_mac_fixtures import github

REPO = Path(__file__).resolve().parent.parent
CONTEXT = "Apple silicon"
REPOSITORY = "tylerlaprade/go2rust"


def checks(kind: str) -> dict[str, bool]:
    lines = (REPO / "tools/mac_checks.txt").read_text(encoding="utf-8").splitlines()
    rows = [line.split() for line in lines]
    names = {row[1]: row[2:] == ["hosted"] for row in rows if row[0] == kind}
    if not names:
        sys.exit(f"tools/mac_checks.txt lists no {kind} checks")
    return names


def here(kind: str) -> list[str]:
    return [name for name, hosted in checks(kind).items() if not hosted]


def only_hosted(kind: str) -> list[str]:
    return [name for name, hosted in checks(kind).items() if hosted]


def git(*words: str) -> str:
    return subprocess.run(
        ["git", *words], cwd=REPO, check=True, stdout=subprocess.PIPE, text=True
    ).stdout.strip()


def tree() -> tuple[str, str]:
    changes = git("status", "--porcelain", "--", ":/", ":!tools/__pycache__")
    return git("rev-parse", "HEAD"), changes


def fixture_of(path: str) -> str:
    folders = path.split("/")[1:]
    return "/".join(folders[: 2 if folders[0] == "XFAIL" else 1])


def fixtures(*, heavy: bool) -> list[str]:
    stress = (REPO / "tools/mac-stress.txt").read_text(encoding="utf-8").strip()
    skipped = (REPO / "tools/go-truth/skipped.txt").read_text(encoding="utf-8")
    left_out = {line.split(":")[0] for line in skipped.splitlines()}
    paths = set(git("ls-tree", "-r", "--name-only", "HEAD", "--", "tests").splitlines())
    names = [
        fixture_of(path)
        for path in sorted(paths)
        if re.fullmatch(r"tests/(XFAIL/)?[^/]+/main\.go", path)
        and path.replace("main.go", "expected_output.txt") in paths
    ]
    return [
        name
        for name in names
        if bool(re.search(stress, base := name.removeprefix("XFAIL/"))) == heavy
        and base not in left_out
    ]


def record(commit: str, state: str, words: str) -> None:
    post = {"context": CONTEXT, "state": state, "description": words[:140]}
    github(f"statuses/{commit}", post=post)
    print(f"{commit}: {state}: {words}")


def commands() -> list[tuple[str, Path, list[str]]]:
    skipped = [word for name in only_hosted("runtime") for word in ("--skip", name)]
    fixtures = str(REPO / "tools/rules_fixtures.sh")
    return [
        ("runtime tests", REPO / "rt", ["cargo", "test", "--", *skipped]),
        ("dev", REPO, [fixtures, *here("dev")]),
        ("release", REPO, [fixtures, *here("release")]),
    ]


def committed() -> str:
    if (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        sys.exit("These checks need a Mac with Apple silicon")
    os.environ.setdefault("GITHUB_REPOSITORY", REPOSITORY)
    commit, changes = tree()
    if changes:
        sys.exit(f"Commit these first, so the result belongs to one commit:\n{changes}")
    github(f"commits/{commit}")
    return commit


def run() -> int:
    commit = committed()
    record(commit, "pending", "Running on a Mac here")
    jobs = str(max(1, (os.cpu_count() or 2) // 2))
    work = Path(tempfile.gettempdir()) / f"go2rust-apple-silicon-{REPO.name}"
    failed = []
    for name, folder, command in commands():
        env = os.environ | {
            "CARGO_BUILD_JOBS": jobs,
            "RULES_JOBS": jobs,
            "RULES_PROFILE": name,
            "RULES_WORK": str(work),
        }
        if name == "runtime tests":
            env["CARGO_TARGET_DIR"] = str(work / "runtime")
        print(f"== {name}", flush=True)
        if subprocess.run(command, cwd=folder, env=env, check=False).returncode:
            failed.append(name)
    if tree() != (commit, ""):
        record(commit, "error", "The files changed while the checks ran")
        return 1
    if failed:
        record(commit, "failure", "Failed: " + ", ".join(failed))
        return 1
    left = sum(len(only_hosted(kind)) for kind in ("runtime", "dev", "release"))
    record(commit, "success", f"All passed; {left} checks are left to the daily run")
    return 0


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["list", ("dev" | "release") as kind]:
            print(*checks(kind), sep="\n")
        case ["list", "heavy"]:
            print(*fixtures(heavy=True), sep="\n")
        case ["run"]:
            sys.exit(run())
        case _:
            sys.exit(
                "usage: tools/mac_checks.py list dev|release|heavy\n       tools/mac_checks.py run"
            )
