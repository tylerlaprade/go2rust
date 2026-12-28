package main

import "fmt"

type point struct{ x, y int }

func (p point) sum() int { return p.x + p.y }

func (p point) list() []int { return []int{p.x, p.y} }

type empty struct{}

type flag struct{ on bool }

type truth bool

type pair[T any] struct{ a, b T }

type line struct{ from, to point }

func ifs(p point, e empty, v any) {
	if (p != point{}) {
		fmt.Println("whole", p)
	}
	if (p == point{1, 2}) && p.x > 0 {
		fmt.Println("half")
	}
	if (p == point{1, 2}) {
		fmt.Println("twice")
	}
	if (e == empty{}) {
		fmt.Println("empty")
	}
	if p == (point{1, 2}) {
		fmt.Println("one side")
	} else if (p == point{3, 4}) {
		fmt.Println("else")
	} else if q := (point{5, 6}); (p != point{} && q != point{}) {
		fmt.Println("init", q)
	}
	if (flag{true}.on) {
		fmt.Println("field")
	}
	if (flag{true}).on {
		fmt.Println("field of parentheses")
	}
	if !(flag{}.on) {
		fmt.Println("not")
	}
	if (!flag{}.on) {
		fmt.Println("not, whole")
	}
	if (point{1, 2}.sum() == 3) {
		fmt.Println("method")
	}
	if (v == point{1, 2}) {
		fmt.Println("interface")
	}
	if v == any(point{1, 2}) {
		fmt.Println("converted")
	}
	if v == (struct{ x int }{1}) {
		fmt.Println("unnamed interface")
	}
	if struct{ x int }{p.x} == struct{ x int }{1} {
		fmt.Println("unnamed")
	}
	if truth(p == point{1, 2}) {
		fmt.Println("a type of its own")
	}
	if bool(p == point{1, 2}) {
		fmt.Println("converted to its own type")
	}
	if (p == point{1, 2} && 'a' != ')') {
		fmt.Println("beside a parenthesis")
	}
	if (truth(p == point{1, 2}) && truth(e == empty{})) {
		fmt.Println("two of them")
	}
	if [2]point{{1, 2}, {}}[0] == p {
		fmt.Println("in an array")
	}
	if [1]point{{1, 2}} == [1]point{p} {
		fmt.Println("arrays")
	}
	if (line{p, point{}} == line{to: point{}, from: p}) {
		fmt.Println("nested")
	}
	if (&point{1, 2}).x == 1 {
		fmt.Println("pointer")
	}
	if (*&point{1, 2} == p) {
		fmt.Println("through a pointer")
	}
	if (func() point { return point{1, 2} }() == p) {
		fmt.Println("function")
	}
	if (map[point]int{{1, 2}: 7}[point{1, 2}] == 7) {
		fmt.Println("map")
	}
}

func fors(p point) {
	for (p != point{}) {
		p = point{}
		fmt.Println("for")
	}
	for i := (point{0, 2}); (i != point{2, 0}); i.x, i.y = i.x+1, i.y-1 {
		fmt.Println("three parts", i)
	}
	for i, n := range (point{8, 9}).list() {
		fmt.Println("range", i, n)
	}
	for i := range (point{2, 0}.x) {
		fmt.Println("count", i)
	}
	for _, q := range [...]point{{1, 1}, {2, 2}} {
		fmt.Println("array", q)
	}
}

func switches(p point) {
	switch (p == point{1, 2}) {
	case true:
		fmt.Println("tag")
	}
	switch (point{1, 2}) {
	case p:
		fmt.Println("literal tag")
	case point{}:
		fmt.Println("no")
	}
	switch q := (point{1, 2}); q {
	case p:
		fmt.Println("init")
	}
	switch (point{p.x, 0}.x) {
	case point{1, 2}.x:
		fmt.Println("field")
		fallthrough
	case (point{4, 4}.x):
		fmt.Println("fell")
	}
	switch v := any(point{1, 2}).(type) {
	case point:
		fmt.Println("type", v)
	}
	switch any(p) {
	case any(point{1, 2}):
		fmt.Println("converted case")
	}
}

func pairs[T comparable](p pair[T], a T) {
	if p == (pair[T]{a, a}) {
		fmt.Println("generic")
	}
	for p == (pair[T]{a, a}) {
		var zero T
		p = pair[T]{b: zero}
	}
}

func tagged(p point) string {
	switch p {
	case point{}:
		return "zero"
	case point{1, 2}, point{2, 1}:
		return "three"
	case (point{3, 4}):
		return "seven"
	}
	return "other"
}

func untagged(p point, n int) string {
	switch {
	case p == point{1, 2} && n > 0:
		return "one, two"
	case point{5, 5} == p:
		return "fives"
	case n == point{2, 2}.sum():
		return "four"
	case n == point{y: 9}.y:
		return "nine"
	case n == [2]point{{1, 1}, {6, 0}}[1].x:
		return "six"
	}
	return "other"
}

func boxed(v any) string {
	switch v {
	case point{1, 2}:
		return "point"
	case struct{ x int }{1}:
		return "unnamed"
	}
	return "other"
}

func equal[T comparable](p pair[T], a T) bool {
	switch p {
	case pair[T]{a, a}:
		return true
	}
	return false
}

func main() {
	ifs(point{1, 2}, empty{}, point{1, 2})
	ifs(point{3, 4}, empty{}, struct{ x int }{1})
	ifs(point{7, 7}, empty{}, nil)
	fors(point{1, 2})
	switches(point{1, 2})
	pairs(pair[string]{"a", "a"}, "a")
	pairs(pair[int]{1, 1}, 1)
	fmt.Println(tagged(point{}), tagged(point{2, 1}), tagged(point{3, 4}), tagged(point{9, 9}))
	fmt.Println(untagged(point{1, 2}, 1), untagged(point{5, 5}, 0), untagged(point{}, 4), untagged(point{}, 9), untagged(point{}, 6), untagged(point{}, 0))
	fmt.Println(equal(pair[string]{"a", "a"}, "a"), equal(pair[int]{1, 2}, 1))
	fmt.Println(boxed(point{1, 2}), boxed(struct{ x int }{1}), boxed(1))
}
