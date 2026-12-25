package main

import (
	"errors"
	"fmt"
	"iter"
	"runtime"
	"sync"
)

func count(n int, end func()) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer end()
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}

func readAfterYield() (s string) {
	for range func(yield func() bool) {
		more := yield()
		fmt.Printf("after yield: %v %q\n", more, s)
		s += "|iterator"
	} {
		return "early"
	}
	return "end"
}

func twoResults() (n int, err error) {
	for i := range count(3, func() { n++; err = errors.Join(err, fmt.Errorf("n is %d", n)) }) {
		if i == 1 {
			return 10, errors.New("body")
		}
	}
	return
}

func swapped() (a, b int) {
	a, b = 1, 2
	for range count(1, func() { a, b = a*10, b*10 }) {
		return b, a
	}
	return
}

func bareReturn() (s string) {
	for i := range count(3, func() { s += "|end" }) {
		s += fmt.Sprint(i)
		if i == 1 {
			return
		}
	}
	return "all"
}

func unnamedResult() int {
	x := 1
	for range count(1, func() { x = 50 }) {
		return x
	}
	return 0
}

func evaluatedOnce() (n int) {
	calls := 0
	next := func() int { calls++; return calls }
	for range count(1, func() { n += 100 * calls }) {
		return next()
	}
	return
}

func deferInBody() (s string) {
	for i := range count(3, func() { s += "|end" }) {
		defer func() { s += fmt.Sprint("|deferred ", i) }()
		if i == 1 {
			return "body"
		}
	}
	return "all"
}

func recoverInBody() (s string) {
	for i := range count(2, func() { s += "|end" }) {
		defer func() { s += fmt.Sprint("|", i, " got ", recover()) }()
		if i == 1 {
			panic("body")
		}
		s = "set"
	}
	return "all"
}

func iteratorPanicsAfterReturn() (s string) {
	defer func() { s += fmt.Sprint("|got ", recover()) }()
	for range func(yield func() bool) { yield(); panic("iterator") } {
		return "early"
	}
	return "end"
}

func iteratorDeferPanics() (s string) {
	defer func() { s += fmt.Sprint("|got ", recover()) }()
	for range count(1, func() { s += "|end"; panic("deferred") }) {
		return "early"
	}
	return "end"
}

func bodyRecoversIterator() (s string) {
	for range func(yield func() bool) { yield(); s += "|iterator"; panic("late") } {
		defer func() { s += fmt.Sprint("|got ", recover()) }()
		return "early"
	}
	return "end"
}

func nested() (s string) {
	for i := range count(2, func() { s += "|outer" }) {
		for j := range count(2, func() { s += "|inner" }) {
			if i == 1 && j == 1 {
				return fmt.Sprint("return ", i, j)
			}
			s += fmt.Sprint(" ", i, j)
		}
	}
	return "end"
}

func nestedInLoop() (s string) {
	for k := range 3 {
		for i := range count(2, func() { s += fmt.Sprint("|end ", k) }) {
			if k == 1 && i == 1 {
				return "early"
			}
		}
	}
	return "end"
}

func labels() (s string) {
outer:
	for k := range 4 {
		for i := range count(3, func() { s += "|outer" }) {
			for j := range count(3, func() { s += "|inner" }) {
				s += fmt.Sprint(" ", k, i, j)
				switch {
				case k == 0:
					continue outer
				case k == 2:
					return "return"
				case j == 1:
					break outer
				}
			}
		}
	}
	return s + " end"
}

func labelsThenReturn() (s string) {
outer:
	for i := range count(3, func() { s += "|outer" }) {
		for j := range count(3, func() { s += "|inner" }) {
			if i == 0 {
				continue outer
			}
			if j == 1 {
				return fmt.Sprint("return ", s)
			}
		}
	}
	return "end"
}

func closureInBody() (s string) {
	for range count(1, func() { s += "|end" }) {
		inner := func() (t string) {
			for range count(1, func() { t += "|own"; s += "seen" }) {
				return "inner"
			}
			return
		}()
		return inner + "," + s
	}
	return
}

func pulled() (s string) {
	next, stop := iter.Pull(count(3, func() { s += "|end" }))
	defer stop()
	for range count(2, func() { v, _ := next(); s += fmt.Sprint("|pulled ", v) }) {
		next()
		return "early"
	}
	return
}

func generic[T any](v, late T) (r T) {
	for range count(1, func() { r = late }) {
		return v
	}
	return
}

type shape struct{ sides []int }

func (h *shape) grow() (r shape, err error) {
	for range count(1, func() { r.sides = append(r.sides, 9); r.sides[0]++ }) {
		return *h, nil
	}
	return
}

func pointsAtResult() (n int) {
	p := &n
	for range count(1, func() { *p += 5 }) {
		return 7
	}
	return
}

func leaves(done chan string) (s string) {
	defer func() { done <- s }()
	for range count(1, func() { s += "|end"; runtime.Goexit() }) {
		return "early"
	}
	return "end"
}

func forwarded() (s string, n int) {
	pair := func() (string, int) { return "pair", 2 }
	for range count(1, func() { s += "|end"; n *= 3 }) {
		return pair()
	}
	return
}

func blankResult() (_ int, s string) {
	for range count(1, func() { s += "|end" }) {
		return 4, "blank"
	}
	return
}

func panicking(yield func() bool) { yield(); panic("after the return") }

func recoveredUnnamed() (int, string) {
	defer func() { fmt.Println("recovered", recover()) }()
	for range panicking {
		return 7, "seven"
	}
	return 0, "none"
}

func recoveredNested() int {
	defer func() { recover() }()
	for range panicking {
		for range func(yield func() bool) { yield() } {
			return 9
		}
	}
	return 0
}

func halfway() (a, b int) {
	defer func() { fmt.Println("halfway", a, b, recover()) }()
	a, b = 7, 8
	for range count(1, func() { a++ }) {
		return 1, boom()
	}
	return
}

func escapes() (n int, get func() int) {
	for range count(1, func() { n = 9 }) {
		return 3, func() int { n++; return n }
	}
	return
}

func otherGoroutine() (n int) {
	it := func(yield func() bool) {
		var wg sync.WaitGroup
		wg.Go(func() { yield(); n *= 2 })
		wg.Wait()
		runtime.GC()
	}
	for range it {
		return 21
	}
	return
}

func boom() int { panic("boom") }

func main() {
	fmt.Println(readAfterYield())
	fmt.Println(twoResults())
	fmt.Println(swapped())
	fmt.Println(bareReturn())
	fmt.Println(unnamedResult())
	fmt.Println(evaluatedOnce())
	fmt.Println(deferInBody())
	fmt.Println(recoverInBody())
	fmt.Println(iteratorPanicsAfterReturn())
	fmt.Println(iteratorDeferPanics())
	fmt.Println(bodyRecoversIterator())
	fmt.Println(nested())
	fmt.Println(nestedInLoop())
	fmt.Println(labels())
	fmt.Println(labelsThenReturn())
	fmt.Println(closureInBody())
	fmt.Println(pulled())
	fmt.Println(generic("value", "late"), generic(1, 2))
	h := shape{[]int{1}}
	fmt.Println(h.grow())
	fmt.Println(h)
	fmt.Println(pointsAtResult())
	done := make(chan string)
	go leaves(done)
	fmt.Println(<-done)
	fmt.Println(forwarded())
	fmt.Println(blankResult())
	fmt.Println(recoveredUnnamed())
	fmt.Println(recoveredNested())
	halfway()
	fmt.Println(otherGoroutine())
	m, get := escapes()
	fmt.Println(m, get(), get())
}
