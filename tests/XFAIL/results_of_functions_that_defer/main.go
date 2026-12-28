package main

import (
	"errors"
	"fmt"
	"iter"
)

type point struct{ x, y int }

var log []string

func note(s string) { log = append(log, s) }

func value(s string, n int) int {
	note(s)
	return n
}

func swallow() { note(fmt.Sprint("swallowed ", recover())) }

func unnamed(n int) (int, string) {
	defer note("unnamed deferred")
	if n > 1 {
		return value("first", n), fmt.Sprint(value("second", n*2))
	}
	return 1, "one"
}

func zerosAfterPanic(fail bool) (point, error, []int) {
	defer swallow()
	if fail {
		panic("unnamed")
	}
	return point{1, 2}, errors.New("kept"), []int{3}
}

func panicInResults(p *point) (int, int) {
	defer swallow()
	return value("before the nil", 5), p.x
}

func changed(n int) (double int, err error) {
	defer func() {
		double *= 2
		if r := recover(); r != nil {
			err = fmt.Errorf("recovered %v with %d", r, double)
		}
	}()
	if n < 0 {
		double = 7
		panic("negative")
	}
	if n == 0 {
		return
	}
	return n, nil
}

func keptByBody(n int) (total int, at point) {
	defer swallow()
	for i := range n {
		total += i
		at.x = i
		if i == 3 {
			panic("too many")
		}
	}
	at.y = total
	return total * 10, at
}

func bareByBody(n int) (total int) {
	defer note("bare")
	total = n
	if n > 2 {
		total++
		return
	}
	return total - 1
}

func mixed(n int) (count int, err error, _ string) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("mixed: %v", r)
		}
	}()
	count = n
	if n > 5 {
		count = 50
		panic("mixed")
	}
	if n > 3 {
		return count + 100, errors.New("large"), "blank"
	}
	return count, err, "blank"
}

func panicsAfterReturn() (n int, s string) {
	defer swallow()
	defer func() {
		n++
		panic("in a deferred call")
	}()
	return 41, "returned"
}

func panicsAfterReturnUnnamed() (int, string) {
	defer swallow()
	defer func() { panic("in a deferred call") }()
	return 42, "stays"
}

func onlyPanics() {
	defer swallow()
	panic("always")
}

func onlyPanicsNamed() (n int, err error) {
	defer func() { err = fmt.Errorf("stopped: %v", recover()) }()
	panic("always")
}

func swapped(a, b int) (x, y int) {
	defer func() { x, y = x*10, y*10 }()
	x, y = a, b
	return y, x
}

func fromCall(n int) (r int, err error) {
	defer func() { r++ }()
	return changed(n)
}

func converted() (any, error) {
	defer note("converted")
	return changedPointer()
}

func changedPointer() (*point, *failure) { return &point{8, 9}, &failure{"typed"} }

type failure struct{ why string }

func (f *failure) Error() string { return f.why }

func numbers(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer note("sequence ends")
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}

func inRange(n, stop int) (int, string) {
	defer note("range deferred")
	for i := range numbers(n) {
		defer note(fmt.Sprint("from the body ", i))
		if i == stop {
			return i, "found"
		}
	}
	return -1, "missing"
}

func inRangeNamed(n, stop int) (at int, how string) {
	defer func() { how += "!" }()
	for i := range numbers(n) {
		at = i
		if i == stop {
			return i * 100, "found"
		}
	}
	how = "missing"
	return
}

func generic[T any](v T, fail bool) (r T, ok bool) {
	defer func() { ok = recover() == nil }()
	if fail {
		r = v
		panic("generic")
	}
	return v, false
}

func forever() (n int) {
	defer func() { recover() }()
	for {
		n++
		if n == 9 {
			panic("enough")
		}
	}
}

func jumps(n int) (steps int) {
	defer note("jumps")
again:
	steps++
	if steps < n {
		goto again
	}
	return steps * 2
}

func ten() (a, b, c, d, e, f, g, h, i int, j string) {
	defer func() { a, j = a+1, j+"." }()
	return 1, 2, 3, 4, 5, 6, 7, 8, 9, "ten"
}

func thirteen() (int, int, int, int, int, int, int, int, int, int, int, int, string) {
	defer swallow()
	return 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, "thirteen"
}

func (p *point) moved(by int) (q *point) {
	defer func() {
		if q != nil {
			q.y = by
		}
	}()
	if by == 0 {
		return nil
	}
	p.x += by
	return p
}

func show(name string, vs ...any) {
	fmt.Println(append([]any{name}, vs...)...)
	for _, s := range log {
		fmt.Println("   ", s)
	}
	log = nil
}

func two[A, B any](a A, b B) []any { return []any{a, b} }

func three[A, B, C any](a A, b B, c C) []any { return []any{a, b, c} }

func main() {
	show("unnamed", two(unnamed(1))...)
	show("unnamed", two(unnamed(4))...)
	show("zerosAfterPanic", three(zerosAfterPanic(false))...)
	show("zerosAfterPanic", three(zerosAfterPanic(true))...)
	show("panicInResults", two(panicInResults(&point{6, 7}))...)
	show("panicInResults", two(panicInResults(nil))...)
	for _, n := range []int{-1, 0, 3} {
		show("changed", two(changed(n))...)
		show("fromCall", two(fromCall(n))...)
	}
	show("keptByBody", two(keptByBody(3))...)
	show("keptByBody", two(keptByBody(6))...)
	show("bareByBody", bareByBody(2), bareByBody(3))
	for _, n := range []int{1, 4, 6} {
		show("mixed", three(mixed(n))...)
	}
	show("panicsAfterReturn", two(panicsAfterReturn())...)
	show("panicsAfterReturnUnnamed", two(panicsAfterReturnUnnamed())...)
	onlyPanics()
	func() {
		defer swallow()
		panic("in a literal")
	}()
	show("onlyPanics", two(onlyPanicsNamed())...)
	show("swapped", two(swapped(1, 2))...)
	v, err := converted()
	show("converted", *v.(*point), err)
	show("inRange", two(inRange(3, 1))...)
	show("inRange", two(inRange(2, 5))...)
	show("inRangeNamed", two(inRangeNamed(3, 2))...)
	show("inRangeNamed", two(inRangeNamed(3, 9))...)
	show("generic", two(generic("text", false))...)
	show("generic", two(generic(2.5, true))...)
	show("forever", forever())
	show("jumps", jumps(4))
	a, b, c, d, e, f, g, h, i, j := ten()
	show("ten", a, b, c, d, e, f, g, h, i, j)
	_, _, _, _, _, _, _, _, _, _, _, twelve, name := thirteen()
	show("thirteen", twelve, name)
	p := &point{1, 1}
	show("moved", p.moved(0) == nil, *p.moved(4))
	literal := func(n int) (r int, err error) {
		defer func() {
			if e := recover(); e != nil {
				r, err = r+1, fmt.Errorf("%v", e)
			}
		}()
		return 100 / n, nil
	}
	show("literal", two(literal(5))...)
	show("literal", two(literal(0))...)
}
