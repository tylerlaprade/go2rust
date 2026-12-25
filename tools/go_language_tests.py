"""Runs the Go distribution's own language tests ($GOROOT/test) as Go
programs and translated by the rule emitter, and compares what they do."""

from __future__ import annotations

import argparse
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path
from typing import NamedTuple

REPO = Path(__file__).resolve().parent.parent
KNOWN = Path(__file__).resolve().parent / "go_language_tests/known.tsv"
KINDS = {"run", "rundir", "runindir"}
NEEDS_ITS_FLAG = re.compile(
    r"-(race|goexperiment|tags|gomodversion)|softfloat|maymorestack"
)
BUILD_SECONDS = 600
RUN_SECONDS = 60
OK = "ok"
SKIPPED = "skipped"
ELSEWHERE = "elsewhere"


class StoppedError(Exception):
    def __init__(self, outcome: str, detail: str) -> None:
        super().__init__(outcome)
        self.outcome = outcome
        self.detail = detail


class Ran(NamedTuple):
    status: int | None
    out: bytes
    err: bytes


def run(command: list[str], cwd: Path, seconds: int, env: dict[str, str]) -> Ran:
    process = subprocess.Popen(
        command,
        cwd=cwd,
        env=env,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    try:
        out, err = process.communicate(timeout=seconds)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        out, err = process.communicate()
        return Ran(None, out, err)
    return Ran(process.returncode, out, err)


def recipe(source: str) -> list[str]:
    for line in source.splitlines():
        if line.startswith("//go:build") or not line.strip():
            continue
        return line.removeprefix("//").split() if line.startswith("// ") else []
    return []


def tests(root: Path) -> list[str]:
    found = []
    for path in root.rglob("*.go"):
        words = recipe(path.read_text(encoding="utf-8", errors="replace"))
        if words and words[0] in KINDS and not NEEDS_ITS_FLAG.search(" ".join(words)):
            found.append(path.relative_to(root).as_posix())
    return sorted(found)


def lay_out(root: Path, name: str, module: Path) -> list[str]:
    source = root / name
    kind, *words = recipe(source.read_text(encoding="utf-8", errors="replace"))
    module.mkdir(parents=True)
    directory = source.with_suffix(".dir")
    if kind == "run":
        shutil.copy(source, module)
    elif kind == "runindir":
        shutil.copytree(directory, module, dirs_exist_ok=True)
    else:
        packages = defaultdict(list)
        for path in sorted(directory.glob("*.go")):
            text = path.read_text(encoding="utf-8")
            declared = re.search(r"^package (\w+)", text, re.MULTILINE)
            packages[declared.group(1) if declared else ""].append((path, text))
        for package, files in packages.items():
            home = module if package == "main" else module / files[0][0].stem
            home.mkdir(exist_ok=True)
            for path, text in files:
                imports = re.sub(r'"\./(\w+)"', r'"test/\1"', text)
                (home / path.name).write_text(imports, encoding="utf-8")
    if not (module / "go.mod").exists():
        version = run(["go", "env", "GOVERSION"], module, 60, dict(os.environ)).out
        language = ".".join(version.decode().removeprefix("go").split(".")[:2]).strip()
        (module / "go.mod").write_text(f"module test\n\ngo {language}\n")
    return [word for word in words if not word.startswith("-")]


class Bench:
    def __init__(self, root: Path, work: Path) -> None:
        self.root = root
        self.work = work
        self.profile = os.environ.get("RULES_PROFILE", "dev")
        self.jobs = os.environ.get("RULES_JOBS", str(os.cpu_count()))
        self.translator = work / "go2rust-rules"
        build = ["go", "build", "-o", str(self.translator), "./cmd/go2rust-rules"]
        built = run(build, REPO, BUILD_SECONDS, dict(os.environ))
        if built.status != 0:
            sys.exit(f"the translator doesn't build: {first_error(built.err)}")

    def outcome(self, name: str) -> tuple[str, str]:
        home = self.work / "test"
        shutil.rmtree(home, ignore_errors=True)
        module, crate = home / "go", home / "rust"
        arguments = lay_out(self.root, name, module)
        try:
            go = run_in_go(module, home / "program", arguments)
            ours = self.run_translated(module, crate, arguments)
        except StoppedError as stopped:
            return stopped.outcome, stopped.detail
        return compare(go, ours)

    def run_translated(self, module: Path, crate: Path, arguments: list[str]) -> Ran:
        env = dict(os.environ)
        translate = [str(self.translator), "-runtime", str(REPO / "rt")]
        translate += ["-cache", str(self.work / "stdlib")]
        if limited_to_some_targets(module):
            translate += ["-targets", this_machine(module)]
        translate += [str(module), str(crate)]
        translated = run(translate, module, BUILD_SECONDS, env)
        if translated.status != 0:
            raise StoppedError(
                "translate", first_error(translated.err + translated.out)
            )
        cargo = env | {
            "CARGO_INCREMENTAL": "0",
            "CARGO_TARGET_DIR": str(self.work / "target"),
        }
        build = ["cargo", "build", "-q", "--profile", self.profile, "-j", self.jobs]
        built = run(build, crate, BUILD_SECONDS, cargo)
        if built.status != 0:
            raise StoppedError("build", first_error(built.err))
        manifest = (crate / "Cargo.toml").read_text(encoding="utf-8")
        name = re.findall(r'^name = "([^"]+)"', manifest, re.MULTILINE)[0]
        folder = "debug" if self.profile == "dev" else self.profile
        program = str(self.work / "target" / folder / name)
        ours = run([program, *arguments], module, RUN_SECONDS, env)
        clean = ["cargo", "clean", "-q", "--profile", self.profile, "-p", name]
        run(clean, crate, BUILD_SECONDS, cargo)
        return ours


def limited_to_some_targets(module: Path) -> bool:
    return any(
        line.startswith("//go:build")
        for path in module.rglob("*.go")
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines()
    )


def this_machine(module: Path) -> str:
    env = run(["go", "env", "GOOS", "GOARCH"], module, 60, dict(os.environ))
    return "/".join(env.out.decode().split())


def run_in_go(module: Path, program: Path, arguments: list[str]) -> Ran:
    env = dict(os.environ)
    build = ["go", "build", "-o", str(program), "."]
    if run(build, module, BUILD_SECONDS, env).status != 0:
        raise StoppedError(ELSEWHERE, "Go doesn't build it here")
    go, again = (
        run([str(program), *arguments], module, RUN_SECONDS, env) for _ in range(2)
    )
    if go.status != 0:
        raise StoppedError(SKIPPED, "it fails or runs too long in Go")
    if go != again:
        raise StoppedError(SKIPPED, "Go prints something else each time")
    return go


def compare(go: Ran, ours: Ran) -> tuple[str, str]:
    if ours.status is None:
        return "time", f"still running after {RUN_SECONDS} s"
    if ours.status != 0:
        return "exit", f"status {ours.status}: {first_error(ours.err)}"
    if ours.out != go.out:
        return "output", first_difference(go.out, ours.out)
    if ours.err != go.err:
        return "stderr", first_difference(go.err, ours.err)
    return OK, ""


def first_error(text: bytes) -> str:
    lines = [
        line for line in text.decode(errors="replace").splitlines() if line.strip()
    ]
    errors = [line for line in lines if re.match(r"(error|panic|fatal)", line)]
    return (errors or lines or ["no output"])[0][:200]


def first_difference(go: bytes, ours: bytes) -> str:
    theirs, mine = (text.decode(errors="replace").splitlines() for text in (go, ours))
    length = max(len(theirs), len(mine))
    theirs += ["(end)"] * (length - len(theirs))
    mine += ["(end)"] * (length - len(mine))
    for number, (expected, got) in enumerate(zip(theirs, mine, strict=True), 1):
        if expected != got:
            return f"line {number}: Go {expected[:80]!r}, ours {got[:80]!r}"
    return "the line endings"


def known(text: str) -> dict[str, set[str]]:
    entries = {}
    for line in text.splitlines():
        name, outcomes, _reason = line.split("\t")
        entries[name] = set(outcomes.split("/"))
    return entries


def problems(outcomes: dict[str, str], listed: dict[str, set[str]]) -> list[str]:
    found = []
    for name, outcome in outcomes.items():
        expected = listed.get(name, {OK})
        if outcome == SKIPPED and name in listed:
            found.append(f"{name} is listed, but it can't be compared with Go")
        elif outcome not in expected | {SKIPPED, ELSEWHERE}:
            found.append(f"{name} should be {'/'.join(sorted(expected))}: {outcome}")
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*", help="such as fixedbugs/issue1.go")
    parser.add_argument("--shard", default="0/1")
    parser.add_argument("--results", type=Path)
    args = parser.parse_args()
    root = Path(
        run(["go", "env", "GOROOT"], REPO, 60, dict(os.environ)).out.decode().strip()
    )
    shard, shards = map(int, args.shard.split("/"))
    every = tests(root / "test")
    if not every:
        sys.exit(f"{root}/test has no tests")
    chosen = args.names or every[shard::shards]
    work = Path(os.environ.get("RULES_WORK") or tempfile.mkdtemp())
    work.mkdir(parents=True, exist_ok=True)
    bench = Bench(root / "test", work)
    outcomes = {}
    for name in chosen:
        outcomes[name], detail = bench.outcome(name)
        line = f"{name}\t{outcomes[name]}\t{detail}"
        print(line, flush=True)
        if args.results:
            with args.results.open("a", encoding="utf-8") as results:
                results.write(line + "\n")
    counts = defaultdict(int)
    for outcome in outcomes.values():
        counts[outcome] += 1
    print(" ".join(f"{outcome}={n}" for outcome, n in sorted(counts.items())))
    found = problems(outcomes, known(KNOWN.read_text(encoding="utf-8")))
    print("\n".join(found))
    return int(found != [])


if __name__ == "__main__":
    sys.exit(main())
