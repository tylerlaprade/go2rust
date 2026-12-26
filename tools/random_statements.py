from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from choices import Choices

PREAMBLE = """package main

import (
	"fmt"
	"runtime"
	"strings"
)

type box struct {
	n    int
	arr  [3]int
	s    []int
	next *box
	p    *int
	f    func(int) int
}

func (b *box) add(v int) *box            { b.n += v; return b }
func (b *box) at(name string, v int) *box { mark(name); return b }
func (b *box) boom(v int) int            { panic("boom") }
func (b *box) same(v int) int            { return v }
func (b box) get() int                   { return b.n }

type getter interface{ get() int }

var (
	zero, big, neg = 0, 9, -1

	np   *int
	nb   *box
	nf   func(int) int
	ni   getter
	nm   map[string]int
	word any = "word"
)

func mark(name string) {
	_, _, line, ok := runtime.Caller(2)
	fmt.Println(name, line, ok)
}

func at(name string, v int) int         { mark(name); return v }
func yes(name string) bool              { mark(name); return true }
func text(name string) string           { mark(name); return "ab" }
func two(name string, v int) (int, int) { mark(name); return v, v }
func boom(v int) int                    { panic("boom") }
func id[T any](v T) T                   { return v }
func use(v ...any)                      {}

func sum(v ...int) int {
	t := 0
	for _, x := range v {
		t += x
	}
	return t
}

func where(name string) {
	err := recover()
	if err == nil {
		fmt.Println(name, "returned")
		return
	}
	kind := ".panic"
	if strings.Contains(fmt.Sprint(err), "nil pointer dereference") {
		kind = ".nil"
	}
	pcs := make([]uintptr, 40)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(1, pcs)])
	for more := true; more; {
		var f runtime.Frame
		f, more = frames.Next()
		if f.Function == "main."+name {
			fmt.Println(name+kind, f.Line, f.Line > 0, err)
			return
		}
	}
	fmt.Println(name+kind, 0, false, err)
}
"""
PANICS = [
    "s[~big]",
    "x /~ zero",
    "x %~ zero",
    "x <<~ neg",
    "*~np",
    "*~b.~p",
    "nb.~n",
    "b.~next.~n",
    "b.~next.~arr[~1]",
    "b.~arr[~big]",
    "b.~s[~1]",
    "b.~f(~1)",
    "b.~boom(~x)",
    "nb.~get()",
    "ni.~get()",
    "nf(~1)",
    "boom(~x)",
    "id(~nb).~n",
    "s[~big:][0]",
    "len(s[~:~big])",
    "[4]int(~s)[0]",
    "[]int{~1, 2}[~big]",
    'int("abc"[~big])',
    "word.~(int)",
    "any(~x).~(getter).~get()",
    "len(make([]int,~ neg))",
    "len(*~(*[]int)(~nil))",
]
ENDS = {
    "i": ["x", "3", "b.n", "at(~@,~ 1)", "at(@, 1)", "at(@, 1)"],
    "t": ['"k"', "t", "text(~@)"],
    "b": ["x > 0", "yes(~@)", "!~yes(@)"],
}
EXPRESSIONS = {
    "i": [
        "$i +~ $i",
        "$i +~ $i",
        "(~$i) *~ ($i)",
        "$i -~ $i -~ $i",
        "-~($i)",
        "$i /~ 2",
        "($i) <<~ 1",
        "id(~$i)",
        "id[int](~$i)",
        "at(@,~ $i)",
        "sum(~$i,~ $i,~ $i)",
        "max(~$i,~ $i)",
        "g(~$i)",
        "b.~add(~$i).~add(~$i).~n",
        "b.~at(@,~ $i).~at(@, 1).~get()",
        "s[~($i)&1]",
        "b.~arr[~($i)&1]",
        "m[~$t]",
        "int(~int8(~$i))",
        "any(~$i).~(int)",
        "len(~$t)",
        "len(append(~s,~ $i))",
        "cap(s[:~($i)&1])",
        "func() int {~ return $i }()",
        "func(v int) int {~ return v + $i~ }(~$i)",
        "box{~n: $i}.~n",
        "[]int{~$i,~ $i}[~1]",
        "map[int]int{~1: $i}[~$i]",
    ],
    "t": [
        "$t +~ $t",
        "$t +~ $t +~ $t",
        "fmt.Sprint(~$i,~ $t)",
        "strings.~ToUpper(~$t)",
        "string(~[]byte(~$t))",
        "t[~($i)&1:]",
    ],
    "b": [
        "$b &&~ $b",
        "($b) ||~ $b",
        "!~($b)",
        "$i <~ $i",
        "$t ==~ $t",
        "any(~$i) ==~ any($i)",
    ],
}
STATEMENTS = [
    "x =~ $i",
    "x +=~ $i",
    "x /=~ zero *~ ($i)",
    "_ =~ $i",
    "y :=~ $i\n_ = y",
    "mod :=~ $i\nx = mod %~ ($i&1 + 1)",
    "var y int =~ $i\n_ = y",
    "var y,~ z =~ $i,~ $i\n_, _ = y, z",
    "var (\ny = $i\nz = $i\n)\n_, _ = y, z",
    "x,~ b.~n =~ $i,~ $i",
    "x, b.n = ~two(@,~ $i)",
    "s =~ append(~s,~ $i,~ $i)",
    "s[~($i)&1] =~ $i",
    "s[~($i)&1] +=~ $i",
    "s[~($i)&1]++",
    "s[~big] =~ $i",
    "m[~$t] =~ $i",
    "m[~$t]++",
    "nm[~$t] =~ $i",
    "nb.~n =~ $i",
    "*~np =~ $i",
    "b.~next.~n +=~ $i",
    "b.~add(~$i).~n =~ $i",
    "b.~add(~$i).~n--",
    "b.~next =~ &box{~n: $i,~ arr: [3]int{~$i},~ s: []int{$i}}",
    "b.~at(@,~ $i).~at(@,~ $i).~add(~$i)",
    "h := b.~add\nh(~$i)",
    "g(~$i)",
    "use(~$i,~ $t,~ $b)",
    "copy(~s,~ []int{$i,~ $i})",
    "delete(~m,~ $t)",
    "v, ok :=~ any(~$i).~(int)\nuse(v, ok)",
    "panic(~fmt.Sprint(~$i))",
    "if (~$b) {\nx = $i\n} else if (~$b) {\nx = $i\n}",
    "if y :=~ ($i); y >~ ($i) {\nx = 1\n}",
    "for i :=~ 0; i <~ 1 +~ 0*($i); i +=~ 1 {\nx += $i\n}",
    "for range ~($i)&1 {\nx += $i\n}",
    "for _, v := range []int{~$i,~ $i} {\nx +=~ v\n}",
    "switch (~$i) {\ncase $i,~ $i:\nx = $i\ncase $i:\ndefault:\nx =~ $i\n}",
    "switch {\ncase $b,~ $b:\nx = $i\ncase ~$b:\n}",
    "c <-~ $i\nx =\n<-c +~ $i",
    "select {\ncase c <-~ $i:\nx = $i\n}",
    "defer use(~$i,~ $i)",
    "defer func(v int) {\nx = v +~ $i\n}(~$i)",
    "done := make(chan int)\ngo func(v int) { close(done) }(~$i)\n<-done",
]
RESULTS = {
    "": ("", ""),
    " int": ("return $i", "_ = "),
    " (int, string)": ("return $i,~ $t", "_, _ = "),
}
REPAIRS = {
    r"\b(zero|big|neg)\b": "1",
    r"\*(\n?)np\b": r"*\1&x",
    r"\*(\n?)b\.(\n?)p\b": r"*\1&b.\2n",
    r"\bnb\b": "b",
    r"\bnf\b": "g",
    r"\bni\b": "b",
    r"\bnm\b": "m",
    r"\bb\.(\n?)next\.": r"b.\1add(0).",
    r"\bb\.(\n?)s\[": r"b.\1arr[",
    r"\bb\.(\n?)(f|boom)\(": r"b.\1same(",
    r"\bboom\(": "id(",
    r"\bword\b": "any(1)",
    r"\bany\((\n?)x\)\.(\n?)\(getter\)": r"any(\1b).\2(getter)",
    r"\[4\]int\(": "[3]int(",
    r"\*(\n?)\(\*\[\]int\)\((\n?)nil\)": r"*\1(\2&s)",
    r"\bpanic\(": "use(",
}
USE_ALL = "use(x, s, b, m, t, c, g)"
HOLE = re.compile(r"~|@|\$[itb]")


class Statements:
    def __init__(self, number: int, choices: Choices) -> None:
        self.name = f"p{number}"
        self.choices = choices
        self.marks = 0
        self.panics = choices.one_in(2)

    def expression(self, kind: str, depth: int) -> str:
        if depth > 0:
            return self.fill(self.choices.pick(EXPRESSIONS[kind]), depth - 1)
        if kind == "i" and self.panics and self.choices.one_in(3):
            self.panics = False
            return self.fill(self.choices.pick(PANICS), 0)
        return self.fill(self.choices.pick(ENDS[kind]), 0)

    def hole(self, hole: str, depth: int) -> str:
        if hole == "~":
            return "\n" if self.choices.one_in(2) else ""
        if hole == "@":
            self.marks += 1
            return f'"{self.name}.{self.marks}"'
        return self.expression(hole[1], depth)

    def fill(self, template: str, depth: int) -> str:
        return HOLE.sub(lambda m: self.hole(m[0], depth), template)

    def statement(self) -> str:
        template = self.choices.pick(STATEMENTS)
        return "{\n" + self.fill(template, self.choices.number(1, 3)) + "\n}"

    def text(self) -> tuple[str, str]:
        result = self.choices.pick(["", "", *RESULTS])
        leave, call = RESULTS[result]
        lines = [
            f"func {self.name}(){result} {{",
            f'defer where("{self.name}")',
            'x, s, t, c := 1, []int{1, 2, 3}, "xyz", make(chan int, 4)',
            "b, m := &box{n: 1}, map[string]int{}",
            "g := func(v int) int { return v + x }",
            *(self.statement() for _ in range(self.choices.number(1, 2))),
            USE_ALL,
            self.fill(leave, 2),
            "}",
        ]
        return "\n".join(lines), f"{call}{self.name}()"


def program(choices: Choices, count: int) -> str:
    functions = [Statements(number, choices).text() for number in range(count)]
    texts, calls = zip(*functions, strict=True)
    return "\n".join([PREAMBLE, *texts, "func main() {", *calls, "}", ""])
