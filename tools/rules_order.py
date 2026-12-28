from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from itertools import zip_longest
from pathlib import Path
from typing import TYPE_CHECKING

from repairs import repaired

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

REPO = Path(__file__).resolve().parent.parent
SHARDS = 3
BUILD_SECONDS = 1800
GO_TRIES = 5
PROGRAMS = [f"{mode}{shard}" for mode in ("shared", "plain") for shard in range(SHARDS)]

OPERANDS = {
    "E": "say(1)",
    "N": "np.n",
    "I": "s[five]",
    "D": "one / zero",
    "R": "st.n",
    "C": "1",
}
ONE_OPERAND = [
    "r = st.n + {X}",
    "r = fnil({X})",
    "r = st.fnil({X})",
    "r = np.f({X})",
    "r = fs[five]({X})",
    "r = st.f({X})",
    "r = pick(nil)({X})",
    "r = st.next.f({X})",
    "r = p.val({X})",
    "r = np.val({X})",
    "r = st.val({X})",
    "r = st.next.val({X})",
    "r = sts[0].val({X})",
    "r = sts[five].val({X})",
    "r = inil.val({X})",
    "r = st.in.val({X})",
    "r = np.in.val({X})",
    "r = np.ptr({X})",
    "r = st.next.ptr({X})",
    "r = np.next.ptr({X})",
    "r = emb.val({X})",
    "r = enil.val({X})",
    "r = enil.ptr({X})",
    "r = np.sub.val({X})",
    "r = np.sub.ptr({X})",
    "r = st.sub.val({X})",
    "defer fnil({X})",
    "defer np.val({X})",
    "defer p.val({X})",
    "defer inil.val({X})",
    "defer st.f({X})",
    "st.n = {X}",
    "np.n = {X}",
    "np.next.n = {X}",
    "st.next.n = {X}",
    "np.sub.v = {X}",
    "*ip = {X}",
    "*np.ip = {X}",
    "*st.ip = {X}",
    "np.s = append(st.s, {X})",
    "st.s = append(np.s, {X})",
    "st.s = append(st.s, {X})",
    "nm[1] = {X}",
    "np.m[1] = {X}",
    "st.m[1] = {X}",
    "np.s[0] = {X}",
    "st.s[0] = {X}",
    "np.arr[0] = {X}",
    "st.a2[1][1] = {X}",
    "st.n += {X}",
    "np.n += {X}",
    "*ip += {X}",
    "*np.ip += {X}",
    "nm[1] += {X}",
    "np.m[1] += {X}",
    "st.m[1] += {X}",
    "st.m[1] /= {X}",
    "np.m[1] /= {X}",
    "np.s[0] += {X}",
    "st.s[0] += {X}",
    "st.s[0] /= {X}",
    "np.n /= {X}",
    "st.s[0] <<= uint({X})",
    "np.str += string(rune(65 + {X}))",
    "loc += {X}",
    "loc = loc + {X}",
    "r = np.s[{X}]",
    "r = st.s[{X}]",
    "r = np.arr[{X}]",
    "r = st.arr[{X}]",
    "r = nm[{X}]",
    "r = np.m[{X}]",
    "r = st.m[{X}]",
    "r = np.str[{X}]",
    "r = st.str[{X}]",
    'r = "abc"[{X}]',
    "r = parr[{X}]",
    "r = sts[{X}].n",
    "r = np.sts[{X}].n",
    "r = np.s[{X}:]",
    "r = np.s[:{X}]",
    "r = st.s[{X}:]",
    "r = np.str[{X}:]",
    "r = np.arr[{X}:]",
    "r = parr[{X}:]",
    "r = np.s[0:{X}:{X}]",
    "np.c <- {X}",
    "st.c <- {X}",
    "delete(np.m, {X})",
    "delete(st.m, {X})",
    "r = copy(np.s, s[{X}:])",
    "r = copy(st.s[{X}:], np.s)",
    "r = len(np.s) + {X}",
    "r = {X} + len(np.s)",
    "r = np.str + string(rune(65 + {X}))",
    "r = []byte(np.str)[{X}]",
    "r = any(np.s) == any({X})",
    "st.s[{X}]++",
    "np.s[{X}]++",
    "st.m[{X}]++",
    "np.m[{X}]++",
    "r = func(a int) int { return a + st.n }({X})",
    'if {X} > st.n { r = "yes" }',
    'switch {X} { case st.n: r = "same"; default: r = "other" }',
    "r = &node{{n: {X}, s: np.s}}",
    "r = [3]int{{2: {X}, 0: st.n}}",
    "r = st.next == nil && {X} > 0",
    "r = named(func() (x, y int) {{ set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return x, set({X}) }})",
    "r = named(func() (x, y int) {{ set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return set({X}), y }})",
    "r = named(func() (x, y int) {{ set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return y, set({X}) + x }})",
    "r = named(func() (x, y int) {{ defer two(1, 2); set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return x, set({X}) }})",
    "r = named(func() (x, y int) {{ defer two(1, 2); set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return set({X}), y }})",
    "r = named(func() (x, y int) {{ defer two(1, 2); set := func(k int) int {{ x += 20; y += 30; return k }}; x, y = 3, 4; return y, set({X}) + x }})",
]
TWO_OPERANDS = [
    "r = {X} + {Y}",
    "r = {X} < {Y}",
    "r = two({X}, {Y})",
    "r = vari({X}, {Y})",
    "r = fmt.Sprint({X}, {Y})",
    "r = gnil({X}, {Y})",
    "r = p.val2({X}, {Y})",
    "r = min({X}, {Y})",
    "s[{X}] = {Y}",
    "st.s[{X}] = {Y}",
    "np.s[{X}] = {Y}",
    "arr[{X}] = {Y}",
    "st.arr[{X}] = {Y}",
    "np.arr[{X}] = {Y}",
    "parr[{X}] = {Y}",
    "m[{X}] = {Y}",
    "st.m[{X}] = {Y}",
    "np.m[{X}] = {Y}",
    "nm[{X}] = {Y}",
    "sts[{X}].n = {Y}",
    "st.sts[{X}].n = {Y}",
    "np.sts[{X}].n = {Y}",
    "st.a2[{X}][{Y}] = 7",
    "ss[{X}][{Y}] = 7",
    "pss[{X}].n = {Y}",
    "s[{X}] += {Y}",
    "st.s[{X}] += {Y}",
    "np.s[{X}] += {Y}",
    "arr[{X}] += {Y}",
    "st.arr[{X}] += {Y}",
    "m[{X}] += {Y}",
    "np.m[{X}] += {Y}",
    "nm[{X}] += {Y}",
    "st.m[{X}] /= {Y}",
    "s[{X}] /= {Y}",
    "arr[{X}] %= {Y}",
    "sts[{X}].n += {Y}",
    "r = s[{X}] + {Y}",
    "r = st.s[{X}] + {Y}",
    "r = ss[{X}][{Y}]",
    "r = st.a2[{X}][{Y}]",
    "r = s[{X}:{Y}]",
    "r = st.s[{X}:{Y}]",
    "r = np.s[{X}:{Y}]",
    "r = str[{X}:{Y}]",
    "r = st.s[0:{X}:{Y}]",
    "r = append(st.s, {X}, {Y})",
    "r = append(np.s, {X}, {Y})",
    "r = append(s[{X}:], {Y})",
    "r = pair{{{X}, {Y}}}",
    "r = pair{{b: {X}, a: {Y}}}",
    "r = &pair{{{X}, {Y}}}",
    "r = []int{{{X}, {Y}}}",
    "r = [2]int{{{X}, {Y}}}",
    "r = []int{{1: {X}, 0: {Y}}}",
    "r = map[int]int{{{X}: {Y}}}",
    "r = []pair{{{{{X}, {Y}}}}}",
    "{{ a, b := {X}, {Y}; r = pair{{a, b}} }}",
    "a, b = {X}, {Y}",
    "s[{X}], s[0] = {Y}, 8",
    "st.n, s[{X}] = 5, {Y}",
    "s[{X}], st.n = 5, {Y}",
    "st.s[{X}], np.n = {Y}, 1",
    "st.s, st.s[{X}] = nil, {Y}",
    "st.m[{X}], st.n = {Y}, 9",
    "loc, s[{X}] = 1, {Y}",
    "a, s[{X}] = 1, {Y}",
    "a, r = func() (int, any) {{ return {X}, {Y} }}()",
    "r = named(func() (x, y int) {{ defer func() {{ recover(); x += 10 }}(); x, y = 3, 4; return {X}, {Y} }})",
    "defer two({X}, {Y})",
    "for i := {X}; i < {Y}; i++ {{ r = i; break }}",
    'switch {X} {{ case {Y}: r = "same"; default: r = "other" }}',
    'if {X} == {Y} {{ r = "same" }}',
    "r = any({X}) == any({Y})",
    "r = {X} > 0 && {Y} > 0",
    "r = float64({X}) / float64({Y})",
    "r = uint({X}) << uint({Y})",
    "for i := range s[{X}:{Y}] {{ r = i }}",
    "for b, s[{X}] = range []int{{4, 5}} {{ r = b + {Y} }}",
    "st.c <- 7; select {{ case s[{X}] = <-st.c: r = {Y}; default: }}",
    "r = {X} > 0 || {Y} > 0",
    "switch 3 {{ case {X} + {Y}: r = 1; fallthrough; default: b = st.n; case say(3): r = 2 }}",
    "switch v := any({X} + {Y}).(type) {{ case int: r = v }}",
    "st.n, p.n, b = {X}, {Y}, st.n",
    "r = map[int]int{{st.n: {X}, {Y}: st.n}}",
    "{{ done := make(chan int, 1); go func(x, y int) {{ done <- two(x, y) }}({X}, {Y}); r = <-done }}",
    "select {{ case s[{X}] = <-st.c: r = {Y}; default: }}",
    "select {{ case st.c <- {X}: r = {Y}; default: }}",
    "for a = 0; a < 2; s[{X}], a = {Y}, a+1 {{ }}",
    "for a, s[{X}] = 0, {Y}; a < 1; a++ {{ }}",
]

REPAIRS = {
    r"\bfive\b": "one",
    r"\bzero\b": "one",
    r"\btwo\(": "two(0*",
    r"\bnp\b": "p",
    r"\bnm\b": "m",
    r"\bparr\b": "(&arr)",
    r"(?<!\.)\bfnil\b": "st.f",
    r"\.fnil\b": ".f",
    r"\bgnil\b": "two",
    r"\binil\b": "st",
    r"\benil\b": "emb",
    r"\*(\w+\.)?ip\b": "loc",
    r"\b\w+\.next\b": "p",
    r"\bpick\(nil\)": "pick(st.f)",
}

SHOW = "show(r, st, s, arr, m, loc, a, b, ss, sts, other)"

PREAMBLE = """package main

import "fmt"

var initial = 1
func bump() int { initial++; return initial }
var start = initial*10+bump()
var entries = []int{initial, bump()}

type sub struct{ v int }

func (u sub) val(a int) int  { return u.v*100 + a }
func (u *sub) ptr(a int) int { return u.v*100 + a }

type valer interface{ val(int) int }

type node struct {
	n    int
	next *node
	s    []int
	arr  [3]int
	a2   [3][3]int
	m    map[int]int
	str  string
	f    func(int) int
	fnil func(int) int
	in   valer
	sub
	sts []node
	ip  *int
	c   chan int
}

func (u node) val(a int) int     { return u.n*100 + a }
func (u node) val2(a, b int) int { return u.n*100 + a*10 + b }
func (u *node) ptr(a int) int    { return u.n*100 + a }

type embed struct{ *node }
type pair struct{ a, b int }

func two(a, b int) int       { return a*10 + b }
func vari(a ...int) int      { return len(a)*100 + a[0] }
func pick(f func(int) int) func(int) int { fmt.Print("pick "); return f }
func named(f func() (int, int)) any { a, b := f(); return pair{a, b} }

func show(r any, st *node, s []int, arr [3]int, m map[int]int, loc, a, b int, ss [][]int, sts []node, other *node) {
	switch v := r.(type) {
	case *node:
		r = v.n
	case *pair:
		r = *v
	}
	var sent any
	if len(st.c) > 0 { sent = <-st.c }
	fmt.Println("=>", r, st.n, st.s, st.arr, st.a2, st.m, st.str, st.sts, sent, s, arr, m, loc, a, b, ss, sts[0].n, sts[1].n, sts[2].n, other.n)
}
"""

NO_PANIC = "<nil>\n"

GUARD = """
func guard(f func()) {
	defer func() { fmt.Println("panic:", recover()) }()
	f()
}
"""


def fill(template: str, x: str, y: str = "") -> str:
    text = template.replace("{{{X}", "\x01{X}").replace("{Y}}}", "{Y}\x02")
    text = text.replace("{{", "\x01").replace("}}", "\x02")
    text = text.replace("{X}", x).replace("{Y}", y.replace("say(1)", "say(2)"))
    return text.replace("\x01", "{").replace("\x02", "}")


def statements() -> list[tuple[str, str]]:
    cases = [(kind, fill(t, x)) for t in ONE_OPERAND for kind, x in OPERANDS.items()]
    changing = {kind: x for kind, x in OPERANDS.items() if kind != "C"}
    cases += [
        (left + right, fill(t, x, y))
        for t in TWO_OPERANDS
        for left, x in changing.items()
        for right, y in changing.items()
    ]
    return cases


def function(number: int, code: str, *, shared: bool) -> str:
    return f"""func case{number}() {{
	five, one, zero := 5, 1, 0
	var np *node
	var fnil func(int) int
	var gnil func(int, int) int
	var inil valer
	var nm map[int]int
	var ip *int
	var parr *[3]int
	var r any
	var a, b int
	loc := 1
	other := &node{{n: 1}}
	st := &node{{n: 1, s: []int{{1, 2, 3}}, m: map[int]int{{1: 5}}, str: "abc", in: sub{{1}}, sub: sub{{2}}, sts: []node{{{{n: 1}}, {{n: 2}}, {{n: 3}}}}, c: make(chan int, 1)}}
	st.f = func(a int) int {{ return a + 1000 }}
	p := st
	s := []int{{1, 2, 3}}
	ss := [][]int{{{{1, 2}}, {{3, 4, 5}}, {{6, 7, 8}}}}
	sts := []node{{{{n: 4}}, {{n: 5}}, {{n: 6}}}}
	pss := []*node{{other, nil, other}}
	arr := [3]int{{1, 2, 3}}
	m := map[int]int{{1: 5}}
	str := "abcdef"
	fs := []func(int) int{{st.f}}
	emb, enil := embed{{st}}, embed{{}}
	say := func(k int) int {{
		fmt.Print("say", k, " ")
		{"loc++" if shared else ""}
		st.n++
		st.s = append([]int{{7}}, st.s...)
		st.str += "z"
		st.sub.v++
		{"sts[0].n++" if shared else ""}
		st.m[1]++
		st.f = func(a int) int {{ return a + 2000 }}
		st.in = sub{{9}}
		return k
	}}
	_, _, _, _, _, _, _, _, _, _, _, _, _, _ = five, one, zero, np, fnil, gnil, inil, nm, ip, parr, p, ss, pss, str
	_, _, _, _, _, _, _ = fs, emb, enil, say, m, sts, s
	_, _, _, _ = arr, loc, a, b
	{"defer func() { " + SHOW + " }()" if shared else ""}
	{code}
	{"" if shared else SHOW}
}}"""


def sample(seed: int | None) -> list[tuple[str, str]]:
    cases = []
    operands = list(OPERANDS.values())
    for mode in ("shared", "plain"):
        for template in ONE_OPERAND + TWO_OPERANDS:
            if seed is None:
                for left, right in (
                    ("E", "E"),
                    ("D", "N") if mode == "shared" else ("R", "E"),
                ):
                    cases.append(
                        (mode, fill(template, OPERANDS[left], OPERANDS[right]))
                    )
                continue

            def pick(slot: str, template: str = template, mode: str = mode) -> str:
                key = f"{seed} {mode} {template} {slot}".encode()
                index, variant = hashlib.sha256(key).digest()[:2]
                x = operands[index % len(operands)]
                return [x, f"two({x}, st.n)", f"({x} + say(1))", f"s[{x}]"][variant % 4]

            cases.append((mode, fill(template, pick("X"), pick("Y"))))
    return cases


def program(cases: list[tuple[str, str]]) -> str:
    functions = "\n".join(
        function(i, code, shared=mode.startswith("shared"))
        for i, (mode, code) in enumerate(cases)
    )
    calls = "\n".join(
        f'\tfmt.Print({json.dumps(f"{kinds} {code}")}, " ")\n\tguard(case{i})'
        for i, (kinds, code) in enumerate(cases)
    )
    return f"{PREAMBLE}{functions}\nfunc main() {{\nfmt.Println(start, entries, initial)\n{calls}\n}}\n{GUARD}"


def results(printed: str) -> list[str]:
    return re.findall(r"(?s).*?panic: [^\n]*\n|.+\Z", printed)


def run(
    command: list[str | Path], where: Path, seconds: int = 300, **settings: str
) -> str:
    done = subprocess.run(
        command,
        cwd=where,
        env=os.environ | settings,
        capture_output=True,
        encoding="utf-8",
        timeout=seconds,
        check=False,
    )
    if done.returncode != 0 or (len(command) == 1 and done.stderr):
        sys.exit(f"{' '.join(map(str, command))} failed:\n{done.stderr[-4000:]}")
    return done.stdout


def build_go(name: str, text: str, source: Path, truth: Path) -> None:
    source.mkdir(parents=True, exist_ok=True)
    (source / "main.go").write_text(text, encoding="utf-8")
    (source / "go.mod").write_text(f"module {name}\ngo 1.24\n", encoding="utf-8")
    run(["go", "build", "-o", truth, "."], source)


def build(name: str, text: str, translator: Path, work: Path) -> tuple[Path, Path]:
    suffix = ".exe" if os.name == "nt" else ""
    source, output = work / "go" / name, work / "rust" / name
    truth = work / f"{name}-go{suffix}"
    build_go(name, text, source, truth)
    run(
        [
            translator,
            "-targets",
            subprocess.check_output(["go", "env", "GOOS", "GOARCH"], text=True)
            .strip()
            .replace("\n", "/"),
            "-runtime",
            REPO / "rt",
            "-cache",
            work / "stdlib",
            source,
            output,
        ],
        REPO,
    )
    profile = os.environ.get("RULES_PROFILE", "dev")
    jobs = os.environ.get("RULES_JOBS", "2")
    run(
        ["cargo", "build", "-q", "--profile", profile, "-j", jobs],
        output,
        seconds=BUILD_SECONDS,
        CARGO_TARGET_DIR=str(work / "target"),
    )
    built = (
        work / "target" / ("debug" if profile == "dev" else profile) / f"{name}{suffix}"
    )
    return truth, built


def printed(exe: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [exe], capture_output=True, encoding="utf-8", timeout=300, check=False
    )


def failure(go: subprocess.CompletedProcess[str]) -> list[str]:
    if go.returncode == 0 and not go.stderr:
        return []
    return [f"Go ended with status {go.returncode}:\n{go.stderr[-4000:]}"]


def go_is_unreliable(settings: Mapping[str, str]) -> bool:
    return settings.get("GO2RUST_NATIVE_GO") == "unreliable"


def matches_go(
    name: str,
    compare_with_new_go_run: Callable[[], list[str]],
    settings: Mapping[str, str],
) -> bool:
    tries = GO_TRIES if go_is_unreliable(settings) else 1
    for attempt in range(1, tries + 1):
        problems = compare_with_new_go_run()
        if not problems:
            return True
        print(f"{name}: differs from run {attempt} of {tries} of Go", flush=True)
        for problem in problems:
            print(f"  {problem}", flush=True)
    return False


def both_panic_after_the_same(want: str, got: str) -> bool:
    before, panicked, go = want.rpartition("panic: ")
    same, also, rust = got.rpartition("panic: ")
    panics = panicked and also and go and rust and NO_PANIC not in {go, rust}
    return bool(panics) and same == before


def panics_go_can_give(cases: list[tuple[str, str]], work: Path) -> list[set[str]]:
    repairs = [[(kinds, c) for c in repaired(code, REPAIRS)] for kinds, code in cases]
    every = [case for some in repairs for case in some]
    if not every:
        return [set() for _ in cases]
    source, truth = work / "go" / "repaired", work / "repaired-go"
    build_go("repaired", program(every), source, truth)
    ran = iter(results(run([truth], work)))
    return [{next(ran).rpartition("panic: ")[2] for _ in some} for some in repairs]


def differs(
    name: str, cases: list[tuple[str, str]], translator: Path, work: Path
) -> bool:
    truth, built = build(name, program(cases), translator, work)
    got = results(run([built], built.parent))

    def problems() -> list[str]:
        go = printed(truth)
        want = results(go.stdout)
        pairs = list(zip_longest(want, got, fillvalue="not run"))
        two_panics = [
            i
            for i, (w, g) in enumerate(pairs[: len(cases)])
            if w != g and both_panic_after_the_same(w, g)
        ]
        possible = panics_go_can_give([cases[i] for i in two_panics], work)
        other = {
            i
            for i, panics in zip(two_panics, possible, strict=True)
            if pairs[i][1].rpartition("panic: ")[2] in panics
        }
        different = [
            f"Go    {w}\n  Rust  {g}"
            for i, (w, g) in enumerate(pairs)
            if w != g and i not in other
        ]
        print(
            f"{name}: {len(want)} statements, {len(got)} ran, "
            f"{len(other)} give another of their panics, {len(different)} differ",
            flush=True,
        )
        if len(want) != len(cases):
            different.append(f"Go ran {len(want)} of {len(cases)} statements")
        return failure(go) + different

    return not matches_go(name, problems, os.environ)


def prepare(folder: str) -> tuple[Path, Path]:
    work = Path(os.environ.get("RULES_WORK") or Path(tempfile.gettempdir()) / folder)
    work.mkdir(parents=True, exist_ok=True)
    translator = work / ("go2rust.exe" if os.name == "nt" else "go2rust")
    run(["go", "build", "-o", translator, "./cmd/go2rust"], REPO)
    return translator, work


def main() -> int:
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--seed", type=int)
    mode.add_argument("--full", action="store_true")
    args = parser.parse_args()
    translator, work = prepare("go2rust-order")
    if not args.full:
        print(
            f"seed: {args.seed}" if args.seed is not None else "fixed cases", flush=True
        )
        return int(differs("orders", sample(args.seed), translator, work))
    failed = []
    for name in PROGRAMS:
        cases = [
            (name + kind, code) for kind, code in statements()[int(name[-1]) :: SHARDS]
        ]
        if differs(name, cases, translator, work):
            failed.append(name)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
