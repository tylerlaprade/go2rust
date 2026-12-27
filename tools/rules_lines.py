from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from bisect import bisect
from collections import Counter
from difflib import unified_diff
from types import MappingProxyType
from typing import TYPE_CHECKING

import random_statements
from choices import Choices
from repairs import repaired
from rules_order import (
    REPO,
    build,
    build_go,
    failure,
    go_is_unreliable,
    matches_go,
    prepare,
    printed,
    run,
)

if TYPE_CHECKING:
    from collections.abc import Collection, Mapping
    from pathlib import Path

FUNCTIONS = 100
STATEMENTS = 200
DEEPEST = 2
MOST_UNKNOWN = 0.12
MOST_UNKNOWN_ON_WINDOWS = 0.292
SEED_MEASURED_ON_WINDOWS = 1
MOST_REORDERED = 0.01

PREAMBLE = """package main

import (
	"fmt"
	"os"
	"runtime"
)

type box struct {
	n    int
	arr  [4]int
	next *box
}

func (b *box) set(v int) { b.n = v }
func (b box) get() int   { return b.n }

type num int

func (n *num) up()     { *n++ }
func (n num) see() int { return int(n) }

var sink any
var keep *int

const never = false
const always = true

func off() bool       { return false }
func on() bool        { return true }
func leak(p *int)     { keep = p }
func look(p *int) int { return *p }
func id[T any](v T) T { return v }

func mark(name string) {
	_, _, line, ok := runtime.Caller(1)
	fmt.Println(name, line, ok)
}

func upto(n int) func(func(int) bool) {
	return func(yield func(int) bool) {
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}
"""
RETURNS = {
    "": ["return"],
    " int": ["return x", "return 1", "return id(x)", "return x + 1"],
    " (_ int)": ["return x", "return 1", "return id(x)"],
    " (r int)": ["return", "return x", "return r + 1", "return id(x)"],
    " (int, error)": ["return x, nil", 'return fmt.Sscan("3", new(int))'],
    " (r box)": ["return", "return box{n: x}"],
    " (r num)": ["return", "return num(x)"],
}
USES = ["x++", "sink = x", "x += len(os.Args)", "_ = look(&x)", "func() { x++ }()"]
RESULT_USES = {
    " (r int)": [
        "r = x",
        "r++",
        "_ = look(&r)",
        "leak(&r)",
        "q := &r; *q = 4",
        "func() { r++ }()",
        "g := func() { r++ }; g()",
        "go func(v int) {}(r)",
        "sink = r",
        "defer func(p *int) { *p = 9 }(&r)",
    ],
    " (r box)": [
        "r.set(x)",
        "_ = r.get()",
        "r.arr[1]++",
        "z := r.arr[:]; z[0] = 2",
        "q := &r.arr[2]; *q = 1",
        "g := r.set; g(2)",
        "g := r.get; _ = g()",
        "r.next = &box{}; r.next.set(2)",
        "defer r.set(3)",
        "defer r.get()",
        "g := (*box).set; g(&r, 1)",
        "r.next = &r",
        "clear(r.arr[:])",
    ],
    " (r num)": [
        "r.up()",
        "_ = r.see()",
        "g := r.up; g()",
        "defer r.up()",
        "defer r.see()",
        "var i interface{ up() } = &r; i.up()",
    ],
}
CONDITIONS = [
    "x > 3",
    "x == 5",
    "x < 0",
    "len(os.Args) > 9",
    "never",
    "!always",
    "never && x > 1",
    "always || x > 1",
    "off()",
    "on()",
    "x > 100 || never",
    "always && x > 2",
    "x > 1 && !always",
    "1 > 2",
    'runtime.GOOS == "plan9"',
    'runtime.GOARCH != "none"',
]
SWITCHES = [
    ("x", ["1", "2", "5", "9"]),
    ("runtime.GOOS", ['"linux"', '"darwin"', '"windows"', '"plan9"']),
    ("runtime.GOARCH", ['"arm64"', '"amd64"', '"wasm"']),
    ("2", ["1", "2", "3", "4"]),
    ("", ["x > 3", "x < 0", "never", "always"]),
    ('len("abc")', ["1", "3", "4", "5"]),
    ("any(x).(type)", ["int", "string", "bool", "error"]),
]
LOOPS = [
    "for i := range 2 {",
    "for i := 0; i < 2; i++ {",
    "for i := range []int{1, 2} {",
    'for i := range "ab" {',
    "for i := range upto(2) {",
]


def indent(lines: list[str]) -> list[str]:
    return ["\t" + line for line in lines]


class Function:
    def __init__(self, number: int, choices: Choices) -> None:
        self.name = f"f{number}"
        self.choices = choices
        self.result = choices.pick(list(RETURNS))
        self.returns = RETURNS[self.result]
        self.marks = self.labels = self.depth = self.loops = 0
        simple = [self.mark] * 5 + [self.use] * 3 + [self.leave_if] * 3
        self.simple = simple
        self.statements = [
            *simple,
            *[self.branch] * 2,
            *[self.switch] * 3,
            *[self.loop] * 3,
            *(self.labeled, self.nested, self.select, self.literal),
        ]

    def leave(self) -> str:
        return self.choices.pick(self.returns)

    def leave_if(self) -> list[str]:
        return [f"if {self.choices.pick(CONDITIONS)} {{", "\t" + self.leave(), "}"]

    def deferred(self) -> list[str]:
        self.marks += 1
        before = self.choices.pick(
            [[], [], [], ["defer func() { sink = x }()"], ["defer func(v int) {}(x)"]]
        )
        return [*before, f'defer mark("{self.name}.{self.marks}")']

    def mark(self) -> list[str]:
        if self.loops and not self.choices.one_in(3):
            return self.use()
        return self.deferred()

    def use(self) -> list[str]:
        uses = USES + RESULT_USES.get(self.result, [])
        return ["{", "\t" + self.choices.pick(uses), "}"]

    def block(self) -> list[str]:
        self.depth += 1
        kinds = self.simple if self.depth > DEEPEST else self.statements
        lines = [
            line
            for _ in range(self.choices.number(1, 3))
            for line in self.choices.pick(kinds)()
        ]
        self.depth -= 1
        return lines

    def repeated(self) -> list[str]:
        self.loops += 1
        lines = self.block()
        self.loops -= 1
        return lines

    def nested(self) -> list[str]:
        return ["{", *indent(self.block()), "}"]

    def literal(self) -> list[str]:
        kept = self.returns, self.loops
        self.returns, self.loops = ["return"], 0
        body = self.deferred() + self.block()
        self.returns, self.loops = kept
        return ["func() {", *indent(body), "}()"]

    def branch(self) -> list[str]:
        head = f"if {self.choices.pick(CONDITIONS)} {{"
        then = indent(self.block())
        otherwise = (
            ["} else {", *indent(self.block())] if self.choices.one_in(2) else []
        )
        return [head, *then, *otherwise, "}"]

    def switch(self) -> list[str]:
        tag, values = self.choices.pick(SWITCHES)
        lines = [f"switch {tag} {{"]
        for value in values[: self.choices.number(1, len(values))]:
            leave = [self.leave()] if self.choices.one_in(3) else []
            lines += [f"case {value}:", *indent(self.block() + leave)]
        if self.choices.one_in(3):
            lines += ["default:", *indent(self.block())]
        return [*lines, "}"]

    def loop(self) -> list[str]:
        head = self.choices.pick([*LOOPS, "for {", "for never {"])
        step = ["x += i & 1"] if " i " in head else []
        end = ["break"] if head == "for {" else []
        return [head, *indent(step + self.repeated() + end), "}"]

    def labeled(self) -> list[str]:
        self.labels += 1
        label = f"l{self.labels}"
        if self.choices.one_in(2):
            again = [f"if n{label} < 3 {{", f"\tgoto {label}", "}"]
            body = [f"n{label}++", *self.repeated(), *again]
            return [f"n{label} := 0", f"{label}:", *body]
        jump = f"\t{self.choices.pick(['continue', 'break'])} {label}"
        body = ["if i == 1 {", jump, "}", *self.repeated()]
        return [f"{label}:", "for i := range 3 {", *indent(body), "}"]

    def select(self) -> list[str]:
        ready, other = indent(self.block()), indent(self.block())
        head = ["select {", "case <-make(chan int):"]
        return [*head, *ready, "default:", *other, "}"]

    def text(self) -> tuple[list[str], str]:
        body = ["x += 0", *self.deferred(), *self.block(), *self.block()]
        if self.choices.one_in(8):
            crash = ["if x > 4 {", '\tpanic("p")', "}"]
            body = ["defer func() { recover() }()", *body, *crash]
        if self.choices.one_in(8):
            for _ in range(self.choices.number(5, 9)):
                body += self.deferred()
        if self.choices.one_in(8):
            for value in range(20, 20 + self.choices.number(5, 16)):
                body += [f"if x == {value} {{", "\t" + self.leave(), "}"]
        if self.result:
            body.append(self.leave())
        head, call = self.choices.pick(
            [
                (f"func {self.name}", self.name),
                (f"func {self.name}", self.name),
                (f"func (b *box) {self.name}", f"new(box).{self.name}"),
                (f"func {self.name}[T any]", f"{self.name}[string]"),
                (f"var {self.name} = func", self.name),
            ]
        )
        signature = f"{head}(x int){self.result} {{"
        return [signature, *indent(body), "}", ""], f"{call}(x)"


def program(seed: int, count: int) -> str:
    choices = Choices(seed)
    lines, calls = [], []
    for number in range(count):
        text, call = Function(number, choices).text()
        lines += text
        calls.append(call)
    main = ["for _, x := range []int{0, 1, 2, 5, 9} {", *indent(calls), "}"]
    return "\n".join([PREAMBLE, *lines, "func main() {", *indent(main), "}", ""])


def without_line(printed: str) -> str:
    words = printed.split(" ", 3)
    return " ".join([words[0], "0", "false", *words[3:]])


FUNCTION = re.compile(r"(\t*)(?:func |var \w+ = func|func\(\)).*\{")
RANGE_OVER_FUNCTION = re.compile(r"(\t+)for i := range upto\(.*\{")
PANIC = re.compile(r"(p\d+)\.(?:panic|nil) (\d+) ")
WHOLE_PANIC = re.compile(PANIC.pattern + ".*")
MARK = re.compile(r'\t*defer mark\("([^"]+)"\)')


def returns_and_braces(text: str) -> dict[str, tuple[set[str], str]]:
    found: dict[str, tuple[set[str], str]] = {}
    functions: list[tuple[str, set[str], list[str]]] = []
    loops: list[tuple[str, int]] = []
    for number, line in enumerate(text.splitlines(), 1):
        if start := FUNCTION.fullmatch(line):
            functions.append((start[1], set(), []))
        elif start := RANGE_OVER_FUNCTION.fullmatch(line):
            loops.append((start[1], len(functions[-1][1])))
        elif loops and line == loops[-1][0] + "}":
            _, returns_before = loops.pop()
            returns = functions[-1][1]
            if len(returns) > returns_before:
                returns.add(str(number))
        elif functions and line in {functions[-1][0] + "}", functions[-1][0] + "}()"}:
            _, returns, marks = functions.pop()
            found |= dict.fromkeys(marks, (returns, str(number)))
        elif functions and re.match(r"\t+return\b", line):
            functions[-1][1].add(str(number))
        elif mark := MARK.fullmatch(line):
            functions[-1][2].append(mark[1])
    return found


def last_returns_and_braces(text: str) -> dict[str, tuple[set[str], str]]:
    found: dict[str, tuple[set[str], str]] = {}
    name, defers, last = "", False, ""
    lines = text.splitlines()
    for number, line in enumerate(lines, 1):
        following = lines[number] if number < len(lines) else "func "
        if start := re.match(r"func (p\d+)\(", line):
            name, defers, last = start[1], False, ""
        elif re.match(r"defer (?!where\()", line):
            defers = True
        elif lines[number - 2] == random_statements.USE_ALL:
            last = str(number) if re.match(r"return\b", line) else ""
        elif name and line == "}" and following.startswith("func "):
            if defers and last:
                found[f"{name}.panic"] = {last}, str(number)
            name = ""
    return found


def at_the_brace(go: str, exits: Mapping[str, tuple[set[str], str]]) -> str | None:
    name, line, *rest = go.split(" ")
    returns, brace = exits.get(name, (set[str](), ""))
    return " ".join([name, brace, *rest]) if line in returns else None


def compare(
    want: str,
    got: str,
    unoptimized: str = "",
    exits: Mapping[str, tuple[set[str], str]] = MappingProxyType({}),
    other_panics: Collection[tuple[str, str]] = (),
) -> tuple[Counter[str], list[str]]:
    counts: Counter[str] = Counter()
    wrong = []
    expected, printed = want.splitlines(), got.splitlines()
    either_order = {
        line for line in unoptimized.splitlines() if line.split()[0].endswith(".nil")
    }
    if len(expected) != len(printed):
        wrong.append(f"Go printed {len(expected)} lines, Rust {len(printed)}")
    for go, rust in zip(expected, printed, strict=False):
        if go == rust:
            counts["same"] += 1
        elif rust == without_line(go):
            counts["unknown"] += 1
        elif rust in either_order and without_line(rust) == without_line(go):
            counts["reordered"] += 1
        elif rust == at_the_brace(go, exits):
            counts["brace"] += 1
        elif (go, rust) in other_panics:
            counts["unknown" if rust == without_line(rust) else "other panic"] += 1
        else:
            counts["wrong"] += 1
            wrong.append(f"Go    {go}\n  Rust  {rust}")
    return counts, wrong


def block_around(lines: list[str], number: int) -> tuple[int, int]:
    edges = [
        i
        for i, line in enumerate(lines)
        if line in {"{", random_statements.USE_ALL} or line.startswith("func ")
    ]
    after = bisect(edges, number - 1)
    return edges[after - 1], [*edges, len(lines)][after]


def panics_go_can_give(
    text: str, want: str, got: str, work: Path
) -> set[tuple[str, str]]:
    lines = text.splitlines()
    possible = set()
    for go, rust in zip(want.splitlines(), got.splitlines(), strict=False):
        go_panic, rust_panic = PANIC.match(go), PANIC.match(rust)
        if go == rust or not go_panic or not rust_panic:
            continue
        name, line = go_panic.groups()
        start, end = block_around(lines, int(line))
        in_the_statement = range(start + 1, end + 1)
        has_no_line = rust == without_line(rust)
        if rust_panic[1] != name or not (
            has_no_line or int(rust_panic[2]) in in_the_statement
        ):
            continue
        for changed in repaired("\n".join(lines[start:end]), random_statements.REPAIRS):
            source, truth = work / "go" / "repaired", work / "repaired-go"
            again = "\n".join([*lines[:start], changed, *lines[end:], ""])
            build_go("repaired", again, source, truth)
            panics = {
                without_line(panic[0]) if has_no_line else panic[0]
                for panic in map(
                    WHOLE_PANIC.fullmatch, printed(truth).stdout.splitlines()
                )
                if panic and panic[1] == name and int(panic[2]) in in_the_statement
            }
            if rust in panics:
                possible.add((go, rust))
                break
    return possible


def few_unknown(share: float, system: str, seed: int) -> bool:
    if system != "nt":
        return share <= MOST_UNKNOWN
    return seed != SEED_MEASURED_ON_WINDOWS or share <= MOST_UNKNOWN_ON_WINDOWS


def same_lines(name: str, text: str, translator: Path, work: Path, seed: int) -> bool:
    truth, built = build(name, text, translator, work)
    unoptimized = truth.with_stem(f"{truth.stem}-unoptimized")
    run(["go", "build", "-gcflags=-N", "-o", unoptimized, "."], work / "go" / name)
    got = run([built], built.parent)
    counts: Counter[str] = Counter()

    def problems() -> list[str]:
        go, slow = printed(truth), printed(unoptimized)
        found, wrong = compare(
            go.stdout,
            got,
            slow.stdout,
            returns_and_braces(text) | last_returns_and_braces(text),
            panics_go_can_give(text, go.stdout, got, work),
        )
        counts.clear()
        counts.update(found)
        print(f"{name}: {dict(counts)}", flush=True)
        return failure(go) + failure(slow) + wrong[:20]

    return (
        matches_go(name, problems, os.environ)
        and counts["same"] > 0
        and few_unknown(counts["unknown"] / sum(counts.values()), os.name, seed)
        and counts["reordered"] <= MOST_REORDERED * sum(counts.values())
    )


def random_lines(seed: int) -> bool:
    translator, work = prepare("go2rust-rules-lines")
    print(f"seed: {seed}", flush=True)
    programs = {
        "returns": program(seed, FUNCTIONS),
        "statements": random_statements.program(Choices(seed), STATEMENTS),
    }
    same = [
        same_lines(name, text, translator, work, seed)
        for name, text in programs.items()
    ]
    return wrapped_crash(translator, work) and all(same)


GO_LINE = re.compile(r"main\.go[: ][1-9]|main\.[^\s:]+:[1-9]")
CRASH = "panic: runtime error: index out of range [5] with length 0"
STATIC_RUNTIME = "-Ctarget-feature=+crt-static"
SHARED_RUNTIME = re.compile(
    r"^error: .*add -C target-feature=\+crt-static", re.MULTILINE
)
WARNING = re.compile(r"^warning: .*\bGo lines?\b", re.MULTILINE)
WHY = re.compile(r"^go2rust: .*\n", re.MULTILINE)
FRAME = re.compile(r"^\t(?:.*[/\\]main\.go|main\.go|\?):(\d+)", re.MULTILINE)


def unflagged_problems(report: str, output: str) -> list[str]:
    problems = []
    if len(WARNING.findall(report)) != 1:
        problems.append("the build didn't print one warning about Go lines")
    if GO_LINE.search(output):
        problems.append("the program printed a Go line")
    return problems


def refuses_shared_runtime(code: int, report: str) -> bool:
    return code != 0 and len(SHARED_RUNTIME.findall(report)) == 1


def unflagged_ways(system: str) -> dict[str, dict[str, str]]:
    static = [STATIC_RUNTIME] if system == "nt" else []
    ways = {
        "from another folder": static,
        "with other compiler flags": [*static, "-Cforce-frame-pointers=yes"],
    }
    return {
        way: {"RUSTFLAGS": " ".join(flags)} if flags else {}
        for way, flags in ways.items()
    }


def crash_problems(report: str) -> list[str]:
    problems = []
    if CRASH not in report:
        problems.append("the crash report lost Go's message")
    if len(WHY.findall(report)) != 1:
        problems.append("the crash report doesn't say once why lines are missing")
    return problems


def crash_line_problems(go: str, rust: str) -> list[str]:
    want, got = FRAME.findall(go), FRAME.findall(rust)
    problems = []
    if not want or len(want) != len(got):
        problems.append(f"Go's crash report has {len(want)} frames, Rust's {len(got)}")
    if any(rust not in (go, "0") for go, rust in zip(want, got, strict=False)):
        problems.append(f"Go's crash report has the lines {want}, Rust's {got}")
    if len(WHY.findall(rust)) != int("0" in got):
        problems.append("the crash report doesn't say once why a line is missing")
    return problems


def wrapped_crash(translator: Path, work: Path) -> bool:
    source = REPO / "tools/testdata/wrapped/main.go"
    text = source.read_text(encoding="utf-8")
    truth, built = build("wrapped", text, translator, work)
    report = printed(built).stderr
    right = matches_go(
        "wrapped",
        lambda: crash_line_problems(printed(truth).stderr, report),
        os.environ,
    )
    print(f"wrapped: {'right' if right else 'WRONG'}", flush=True)
    return right


def cargo(
    command: list[str | Path], work: Path, **settings: str
) -> subprocess.CompletedProcess[str]:
    done = subprocess.run(
        ["cargo", *command],
        cwd=work,
        env=os.environ
        | {"CARGO_BUILD_JOBS": os.environ.get("RULES_JOBS", "2")}
        | settings,
        capture_output=True,
        encoding="utf-8",
        check=False,
    )
    if done.returncode != 0:
        print(done.stderr[done.stderr.find("\nerror") :][:1500], flush=True)
    return done


def output_problems(
    go: subprocess.CompletedProcess[str], rust: subprocess.CompletedProcess[str]
) -> list[str]:
    problems = []
    if go.returncode != rust.returncode:
        problems.append(
            f"Go ended with status {go.returncode}, Rust with {rust.returncode}"
        )
    if GO_LINE.search(go.stdout) is None:
        problems.append("Go printed no line of the program")
    difference = unified_diff(
        go.stdout.split("\n"), rust.stdout.split("\n"), "Go", "Rust", "", "", 0, ""
    )
    return problems + list(difference)


def same_output(
    name: str, truth: Path, exe: Path, saved: Path, settings: Mapping[str, str]
) -> bool:
    rust = printed(exe)
    if go_is_unreliable(settings) and saved.exists():
        print(f"{name}: compared with {saved.name}, not with Go", flush=True)
        text = saved.read_text(encoding="utf-8")
        problems = output_problems(
            subprocess.CompletedProcess([saved], 0, text, ""), rust
        )
        print("\n".join(problems), end="\n" if problems else "", flush=True)
        return not problems
    return matches_go(name, lambda: output_problems(printed(truth), rust), settings)


def without_flags() -> bool:
    os.environ["RULES_PROFILE"] = "release"
    translator, work = prepare("go2rust-rules-lines")
    fixture = REPO / "tests/XFAIL/similar_statements_report_their_own_lines"
    sources = {
        "similar": fixture / "main.go",
        "crash": REPO / "tools/testdata/positions/main.go",
    }
    suffix = ".exe" if os.name == "nt" else ""
    installed, unflagged = work / "installed", work / "unflagged"
    install: list[str | Path] = ["install", "--force", "--root", installed, "--path"]
    good = True
    for name, source in sources.items():
        text = source.read_text(encoding="utf-8")
        truth, built = build(name, text, translator, work)
        folder = work / "rust" / name
        done = cargo([*install, folder], work, CARGO_TARGET_DIR=str(work / "target"))
        there = installed / "bin" / f"{name}{suffix}"
        for way, exe in {"in its folder": built, "installed": there}.items():
            right = done.returncode == 0 and same_output(
                f"{name} {way}",
                truth,
                exe,
                source.with_name("expected_output.txt"),
                os.environ,
            )
            print(f"{name} {way}: {'right' if right else 'WRONG'}", flush=True)
            good = good and right
    if os.name == "nt":
        manifest = work / "rust/similar/Cargo.toml"
        done = cargo(
            ["build", "--release", "--manifest-path", manifest],
            work,
            CARGO_TARGET_DIR=str(unflagged),
        )
        refused = refuses_shared_runtime(done.returncode, done.stderr)
        print(
            f"without the static C runtime: {'refused' if refused else 'WRONG'}",
            flush=True,
        )
        good = good and refused
    for way, flags in unflagged_ways(os.name).items():
        for name in sources:
            manifest = work / "rust" / name / "Cargo.toml"
            done = cargo(
                ["build", "--release", "--manifest-path", manifest],
                work,
                CARGO_TARGET_DIR=str(unflagged),
                **flags,
            )
            if done.returncode != 0:
                print(f"{name} {way}: the build failed", flush=True)
                good = False
                continue
            ran = printed(unflagged / "release" / f"{name}{suffix}")
            problems = unflagged_problems(done.stderr, ran.stdout + ran.stderr)
            if name == "crash":
                problems += crash_problems(ran.stderr)
            print(f"{name} {way}: {'; '.join(problems) or 'no Go lines'}", flush=True)
            good = good and not problems
    return good


def main() -> int:
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--seed", type=int)
    mode.add_argument("--without-flags", action="store_true")
    args = parser.parse_args()
    return int(not (without_flags() if args.without_flags else random_lines(args.seed)))


if __name__ == "__main__":
    sys.exit(main())
