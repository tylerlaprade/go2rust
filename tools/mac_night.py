from __future__ import annotations

import json
import os
import re
import signal
import struct
import subprocess
import sys
import tempfile
import threading
import time
from datetime import datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING

from mac_checks import CONTEXT, REPO, commands, committed, git, record, tree
from retry_mac_fixtures import github

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Iterator

PROFILES = ("dev", "release")
SWAP_LIMIT = 4 * 1024**3
WATCH_SECONDS = 2
TIME_FOR_SHARED_CRATES = timedelta(minutes=5)
SELF_TRANSLATION = "self-translation"
TESTED = ("cmd", "rules", "facts", "order", "plain", "prints", "rt", "tests", "tools")


def now() -> datetime:
    return datetime.now().astimezone()


def stamp() -> str:
    return now().isoformat(timespec="microseconds")


def changes_since(commit: str, *paths: str) -> list[str]:
    diff = ("diff", "--no-ext-diff", "--name-only", "--no-renames", commit, "HEAD")
    return git(*diff, "--", *paths, "go.mod", "go.sum").splitlines()


def fixture_of(path: str) -> str:
    folders = path.split("/")[1:]
    return "/".join(folders[: 2 if folders[0] == "XFAIL" else 1])


def fixtures() -> list[str]:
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
        if not re.search(stress, base := name.removeprefix("XFAIL/"))
        and base not in left_out
    ]


class Rounds:
    def __init__(self, file: Path) -> None:
        self.file = file
        self.state = {
            "round": {"profile": PROFILES[0], "began": stamp()},
            "passed": {profile: {} for profile in PROFILES},
            "failed": [],
            "nights": [],
            "rounds": [],
        }
        if file.exists():
            self.state = json.loads(file.read_text(encoding="utf-8"))

    def save(self) -> None:
        self.file.parent.mkdir(parents=True, exist_ok=True)
        new = self.file.with_suffix(".new")
        new.write_text(json.dumps(self.state, indent=1) + "\n", encoding="utf-8")
        new.replace(self.file)

    @property
    def profile(self) -> str:
        return self.state["round"]["profile"]

    @property
    def passed(self) -> dict[str, dict[str, str]]:
        return self.state["passed"][self.profile]

    def note_pass(self, name: str, commit: str) -> None:
        self.passed[name] = {"commit": commit, "at": stamp()}
        self.save()

    def changed(self, names: list[str]) -> set[str]:
        commits = {self.passed[name]["commit"] for name in names if name in self.passed}
        touched = {
            commit: {
                fixture_of(path)
                for path in changes_since(commit, "tests")
                if path.startswith("tests/")
            }
            for commit in commits
        }
        return {
            name
            for name in names
            if name not in self.passed or name in touched[self.passed[name]["commit"]]
        }

    def left(self, names: list[str]) -> list[str]:
        changed = self.changed(names)
        old = [
            name
            for name in names
            if name not in changed
            and self.passed[name]["at"] < self.state["round"]["began"]
        ]
        first = sorted(changed, key=lambda name: (name in self.passed, name))
        rest = sorted(old, key=lambda name: self.passed[name]["at"])
        failed = self.state["failed"]
        return sorted(first + rest, key=lambda name: name not in failed)

    def nothing_new(self) -> bool:
        if not self.state["rounds"]:
            return False
        ended = self.state["rounds"][-1]["commit"]
        last = self.state["nights"][-1]
        return last["commit"] == ended and not changes_since(ended, *TESTED)

    def finish(self, names: list[str], commit: str) -> bool:
        if self.left(names):
            return False
        commits = {self.passed[name]["commit"] for name in names}
        done = {**self.state["round"], "ended": stamp(), "commit": commit}
        self.state["rounds"].append({**done, "commits": len(commits)})
        after = PROFILES[(PROFILES.index(self.profile) + 1) % len(PROFILES)]
        self.state["round"] = {"profile": after, "began": stamp()}
        self.save()
        return True


def swap_used() -> int:
    command = ["sysctl", "-b", "vm.swapusage"]
    raw = subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout
    return struct.unpack_from("QQQ", raw)[2]


class OutOfSwapError(Exception):
    pass


class Runner:
    def __init__(self, end: datetime, work: Path, profile: str) -> None:
        self.end = end
        self.before = swap_used()
        self.most = self.before
        self.env = os.environ | {
            "CARGO_BUILD_JOBS": "1",
            "CARGO_INCREMENTAL": "0",
            "GOFLAGS": "-p=1",
            "RULES_JOBS": "1",
            "RULES_PROFILE": profile,
            "RULES_WORK": str(work),
            "RUST_TEST_THREADS": "1",
        }

    @property
    def swapped(self) -> bool:
        return self.most - self.before > SWAP_LIMIT

    def watch(
        self, group: subprocess.Popen, end: datetime, done: threading.Event
    ) -> None:
        while not done.wait(WATCH_SECONDS):
            self.most = max(self.most, swap_used())
            if self.swapped or now() >= end:
                os.killpg(group.pid, signal.SIGKILL)
                return

    def run(
        self,
        command: list[str],
        folder: Path = REPO,
        *,
        end: datetime | None = None,
        read: Callable[[Iterable[str]], object] = list,
        **env: str,
    ) -> bool | None:
        end = end or self.end
        if now() >= end:
            return None
        started = time.monotonic()
        print(f"== {' '.join(command[:4])}", flush=True)
        done = threading.Event()
        with subprocess.Popen(
            command,
            cwd=folder,
            env=self.env | env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            encoding="utf-8",
            errors="replace",
            start_new_session=True,
        ) as group:
            watcher = threading.Thread(target=self.watch, args=(group, end, done))
            watcher.start()
            try:
                read(printed(group.stdout))
                code = group.wait()
            except BaseException:
                os.killpg(group.pid, signal.SIGKILL)
                raise
            finally:
                done.set()
                watcher.join()
        print(f"   {time.monotonic() - started:.0f} seconds", flush=True)
        if self.swapped:
            raise OutOfSwapError
        if code == -signal.SIGKILL and now() >= end:
            return None
        return code == 0


def printed(lines: Iterable[str]) -> Iterator[str]:
    for line in lines:
        print(line, end="", flush=True)
        yield line


def results(lines: Iterable[str], names: list[str]) -> Iterator[tuple[str, bool]]:
    ahead = iter(names)
    name = next(ahead, None)
    for line in lines:
        match line.split():
            case [first, ("ok" | "run" | "build" | "translate") as result] if (
                first == name
            ):
                yield name, result == "ok"
                name = next(ahead, None)


class Night:
    def __init__(self, rounds: Rounds, commit: str, names: list[str]) -> None:
        self.rounds = rounds
        self.commit = commit
        self.names = names
        self.began = stamp()
        self.checks: list[str] = []
        self.passed: list[str] = []
        self.failed: list[str] = []

    def note(self, name: str, *, passed: bool | None) -> None:
        if passed is None:
            return
        if not passed:
            self.failed.append(name)
            return
        if name in self.names:
            self.passed.append(name)
        else:
            self.checks.append(name)
        if name in self.names or name == SELF_TRANSLATION:
            self.rounds.note_pass(name, self.commit)

    def every_night(self, runner: Runner, work: Path) -> None:
        [(name, folder, command), *_] = commands()
        target = str(work / "runtime")
        self.note(name, passed=runner.run(command, folder, CARGO_TARGET_DIR=target))
        seed = str(int(time.time()))
        orders = [sys.executable, "tools/rules_order.py", "--seed", seed]
        self.note("random evaluation orders", passed=runner.run(orders))
        tests = str(REPO / "tools/rules_translator_tests.sh")
        for part in ("rest", "builds", "folders", "small"):
            self.note(f"translator tests, {part}", passed=runner.run([tests, part]))

    def fixtures(self, runner: Runner, left: list[str]) -> None:
        seen = 0

        def read(lines: Iterable[str]) -> None:
            nonlocal seen
            for name, passed in results(lines, left):
                seen += 1
                self.note(name, passed=passed)

        command = [str(REPO / "tools/rules_fixtures.sh"), *left]
        end = runner.end - TIME_FOR_SHARED_CRATES
        finished = runner.run(command, end=end, read=read)
        if finished is not None and seen != len(left):
            self.failed.append("the fixture runner stopped early")

    def shared_crates(self, runner: Runner, work: Path) -> None:
        if (work / "stdlib").exists():
            command = ["go", "run", "./tools/fresh-crates"]
            command += ["-translator", str(work / "go2rust")]
            command += ["-cache", str(work / "stdlib")]
            self.note("shared crates", passed=runner.run(command))

    def run(self, runner: Runner, work: Path) -> None:
        left = self.rounds.left([SELF_TRANSLATION, *self.names])
        print(f"{self.commit}: {self.rounds.profile}, {len(left)} left in this round")
        self.every_night(runner, work)
        if SELF_TRANSLATION in left:
            left.remove(SELF_TRANSLATION)
            command = [str(REPO / "tools/rules_selfhost.sh")]
            self.note(SELF_TRANSLATION, passed=runner.run(command))
        if left:
            self.fixtures(runner, left)
            self.shared_crates(runner, work)

    def words(self) -> str:
        if self.failed:
            return "Failed in the night run: " + ", ".join(self.failed)
        return (
            f"Not a full pass: {len(self.passed)} of {len(self.names)} "
            f"{self.rounds.profile} fixtures and {len(self.checks)} other checks passed"
        )

    def finish(self, swap_growth: int) -> int:
        if tree() != (self.commit, ""):
            self.failed.append("the files changed while the checks ran")
        self.rounds.state["failed"] = self.failed
        self.rounds.state["nights"].append(
            {
                "commit": self.commit,
                "began": self.began,
                "ended": stamp(),
                "profile": self.rounds.profile,
                "checks": self.checks,
                "fixtures": len(self.passed),
                "failed": self.failed,
                "swap growth": swap_growth,
            }
        )
        self.rounds.save()
        if self.failed:
            record(self.commit, "failure", self.words())
            return 1
        statuses = github(f"commits/{self.commit}/status")["statuses"]
        judged = [s for s in statuses if s["context"] == CONTEXT]
        if not any(s["state"] in ("success", "failure", "error") for s in judged):
            record(self.commit, "pending", self.words())
        profile = self.rounds.profile
        if self.rounds.finish([SELF_TRANSLATION, *self.names], self.commit):
            print(f"Round finished: every {profile} fixture has passed")
        return 0


def main(file: Path, end: datetime) -> int:
    if now() >= end:
        sys.exit(f"It is past {end}, so nothing ran")
    commit = committed()
    rounds = Rounds(file)
    if rounds.nothing_new():
        print("Nothing these checks test has changed since", commit)
        return 0
    night = Night(rounds, commit, fixtures())
    with tempfile.TemporaryDirectory(prefix="go2rust-night-") as folder:
        work = Path(folder)
        runner = Runner(end, work, rounds.profile)
        try:
            night.run(runner, work)
        except OutOfSwapError:
            night.failed.append("stopped, because swap grew by more than 4 GiB")
        return night.finish(runner.most - runner.before)


if __name__ == "__main__":
    match sys.argv[1:]:
        case [state_file, end]:
            sys.exit(main(Path(state_file), datetime.fromisoformat(end).astimezone()))
        case _:
            sys.exit("usage: tools/mac_night.py STATE_FILE 2027-01-01T02:30")
