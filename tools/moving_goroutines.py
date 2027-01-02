from __future__ import annotations

import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
HERE = REPO / "tools" / "moving_goroutines"
MOVES = HERE / "every_switch.patch"
RUNTIMES = {
    "ordinary": (),
    "moving": (MOVES,),
    "kept_thread_state": (MOVES, HERE / "kept_thread_state.patch"),
    "lost_wake_up": (HERE / "lost_wake_up.patch",),
}
PRINTS = {"storm": b"2880 2880 48 0\n", "meet": b"all met 400\n"}
RUNS = (
    ("storm", "moving", 2),
    ("storm", "ordinary", 1),
    ("meet", "moving", 1),
    ("meet", "ordinary", 1),
)
PLANTED = (("storm", "kept_thread_state"), ("meet", "lost_wake_up"))
PROCESSORS = ("", "2", "4", "8", "1")
AT_ONCE, LONGEST_RUN, ENOUGH_FAILURES = 2, 180, 3
SUFFIX = ".exe" if platform.system() == "Windows" else ""
STARTS = re.compile(
    r"^[^/\"]*\bgo (func\b|[\w.]+[\[(])|\.Go\(|iter\.Pull|time\.AfterFunc", re.MULTILINE
)


def copy_runtime(folder: Path, patches: tuple[Path, ...]) -> Path:
    shutil.rmtree(folder, ignore_errors=True)
    copied = folder / "rt"
    shutil.copytree(REPO / "rt", copied, ignore=shutil.ignore_patterns("target"))
    for patch in patches:
        subprocess.run(
            ["git", "apply", "--unsafe-paths", patch], cwd=folder, check=True
        )
    return copied


def build(translator: Path, work: Path, program: str, runtime: str) -> Path:
    folder = work / runtime
    rt = folder / "rt"
    if not rt.exists():
        copy_runtime(folder, RUNTIMES[runtime])
    out = folder / program
    subprocess.run(
        [translator, "-runtime", rt, "-cache", folder / "stdlib", ".", out],
        cwd=HERE / program,
        check=True,
    )
    built = subprocess.run(
        ["cargo", "build", "-q", "--release"],
        cwd=out,
        env=os.environ
        | {
            "CARGO_TARGET_DIR": str(folder / "target"),
            "CARGO_INCREMENTAL": "0",
            "CARGO_PROFILE_RELEASE_STRIP": "none",
        },
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if built.returncode:
        sys.exit(f"{program} on the {runtime} runtime doesn't build\n{built.stderr}")
    return folder / "target" / "release" / (program + SUFFIX)


def stacks(pid: int) -> str:
    for command in (
        ["sample", str(pid), "1"],
        ["sudo", "-n", "gdb", "-p", str(pid), "-batch", "-ex", "thread apply all bt"],
    ):
        if shutil.which(command[0]):
            seen = subprocess.run(command, capture_output=True, text=True, check=False)
            return seen.stdout[:40000]
    return ""


def run_once(program: Path, processors: str, want: bytes) -> tuple[str, str]:
    env = os.environ | ({"GOMAXPROCS": processors} if processors else {})
    with subprocess.Popen(
        [program], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT
    ) as running:
        try:
            printed, _ = running.communicate(timeout=LONGEST_RUN)
        except subprocess.TimeoutExpired:
            seen = stacks(running.pid)
            running.kill()
            printed, _ = running.communicate()
            return "hung", printed[:4000].decode(errors="replace") + seen
    if running.returncode == 0 and printed == want:
        return "right", ""
    said = printed[:4000].decode(errors="replace")
    return "wrong", f"exit {running.returncode}\n{said}"


def repeat(program: Path, seconds: float, want: bytes, enough: int) -> Counter[str]:
    counts: Counter[str] = Counter()
    lock = threading.Lock()
    until = time.monotonic() + seconds

    def runs(turn: int) -> None:
        while time.monotonic() < until and failures(counts) < enough:
            processors = PROCESSORS[turn % len(PROCESSORS)]
            turn += 1
            result, said = run_once(program, processors, want)
            with lock:
                counts[result] += 1
                if result != "right":
                    name = processors or "default"
                    print(f"{result} with GOMAXPROCS={name}: {said}", flush=True)

    threads = [threading.Thread(target=runs, args=(n,)) for n in range(AT_ONCE)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    return counts


def failures(counts: Counter[str]) -> int:
    return counts["wrong"] + counts["hung"]


def stays_right(counts: Counter[str]) -> bool:
    return counts["right"] > 0 and failures(counts) == 0


def with_goroutines(tests: Path) -> list[str]:
    return sorted(
        main.parent.relative_to(tests).as_posix()
        for pattern in ("*/main.go", "XFAIL/*/main.go")
        for main in tests.glob(pattern)
        if (main.parent / "expected_output.txt").exists()
        and STARTS.search(main.read_text(encoding="utf-8"))
    )


def fixtures_pass(work: Path, names: list[str]) -> bool:
    env = os.environ | {
        "RULES_RUNTIME": (work / "moving" / "rt").as_posix(),
        "RULES_WORK": (work / "fixtures").as_posix(),
        "RULES_PROFILE": "release",
    }
    script = (REPO / "tools" / "rules_fixtures.sh").as_posix()
    bash = shutil.which("bash") or "bash"
    return subprocess.run([bash, script, *names], env=env, check=False).returncode == 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--seconds", type=int, default=300)
    parser.add_argument("--part", default="0/1", help="which fixtures, such as 3/7")
    parser.add_argument("--work", type=Path)
    chosen = parser.parse_args()
    work = (chosen.work or Path(tempfile.gettempdir()) / "go2rust-moving").resolve()
    work.mkdir(parents=True, exist_ok=True)
    translator = work / f"go2rust{SUFFIX}"
    subprocess.run(
        ["go", "build", "-o", translator, "./cmd/go2rust"], cwd=REPO, check=True
    )
    failed = []
    for program, runtime, share in RUNS:
        name = f"{program} on the {runtime} runtime"
        built = build(translator, work, program, runtime)
        seconds = chosen.seconds * share
        counts = repeat(built, seconds, PRINTS[program], ENOUGH_FAILURES)
        print(f"{name}: {dict(counts)}", flush=True)
        if not stays_right(counts):
            failed.append(name)
    for program, runtime in PLANTED:
        built = build(translator, work, program, runtime)
        counts = repeat(built, chosen.seconds, PRINTS[program], 1)
        print(f"{program} with {runtime} planted: {dict(counts)}", flush=True)
        if not failures(counts):
            failed.append(f"{program} doesn't notice {runtime}")
    part, parts = map(int, chosen.part.split("/"))
    names = with_goroutines(REPO / "tests")[part % parts :: parts]
    print(f"{len(names)} fixtures on the moving runtime", flush=True)
    if not fixtures_pass(work, names):
        failed.append("fixtures on the moving runtime")
    for name in failed:
        print(f"FAILED: {name}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
