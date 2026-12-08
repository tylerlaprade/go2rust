// iter.Pull and iter.Pull2 turn a push iterator into next and stop
// functions: next gives one value at a time, stop ends the sequence early,
// and a panic in the sequence comes out of next. A value next gives is a
// copy. The sequence runs as a coroutine, taking turns with its caller.
package main

import (
	"fmt"
	"iter"
	"maps"
	"slices"
	"strings"
	"sync"
)

type Point struct{ X, Y int }

func count(n int, log *[]string) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer func() { *log = append(*log, fmt.Sprint("count done ", n)) }()
		for i := 0; ; i++ {
			if n >= 0 && i >= n {
				return
			}
			if !yield(i) {
				*log = append(*log, fmt.Sprint("stopped at ", i))
				return
			}
		}
	}
}

func zip[A, B any](a iter.Seq[A], b iter.Seq[B]) iter.Seq2[A, B] {
	return func(yield func(A, B) bool) {
		na, sa := iter.Pull(a)
		defer sa()
		nb, sb := iter.Pull(b)
		defer sb()
		for {
			x, ok1 := na()
			y, ok2 := nb()
			if !ok1 || !ok2 || !yield(x, y) {
				return
			}
		}
	}
}

func main() {
	var log []string
	next, stop := iter.Pull(count(-1, &log))
	for i := 0; i < 3; i++ {
		v, ok := next()
		fmt.Print(v, ok, " ")
	}
	stop()
	stop()
	v, ok := next()
	fmt.Println("|", v, ok, log)

	words := iter.Seq[string](slices.Values(strings.Fields("alpha beta gamma")))
	for w, n := range zip(words, count(10, &log)) {
		fmt.Print(w, "=", n, " ")
	}
	fmt.Println()
	pts := []Point{{1, 2}, {3, 4}}
	np, sp := iter.Pull(slices.Values(pts))
	p, _ := np()
	p.X = 100
	q, _ := np()
	_, done := np()
	sp()
	fmt.Println(p, q, done, pts)

	m := map[string]int{"a": 1, "b": 2}
	n2, s2 := iter.Pull2(maps.All(m))
	total := 0
	for {
		k, val, ok := n2()
		if !ok {
			break
		}
		total += val
		_ = k
	}
	s2()
	fmt.Println(total)

	boom := func(yield func(int) bool) {
		yield(1)
		panic("boom in seq")
	}
	nb, sb := iter.Pull(boom)
	defer sb()
	fmt.Println(nb())
	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		nb()
	}()
	fmt.Println(nb())
	fmt.Println(len(log), log[len(log)-1])

	// Workers pull from iterators of their own, and one pulls from an
	// iterator whose values another goroutine sends.
	sums := make([]int, 3)
	var wg sync.WaitGroup
	for w := range sums {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var own []string
			next, stop := iter.Pull(count(w+3, &own))
			defer stop()
			for {
				v, ok := next()
				if !ok {
					break
				}
				sums[w] += v
			}
		}()
	}
	wg.Wait()
	ch := make(chan int)
	go func() {
		for i := 1; i <= 4; i++ {
			ch <- i * i
		}
		close(ch)
	}()
	fromChan := func(yield func(int) bool) {
		for v := range ch {
			if !yield(v) {
				return
			}
		}
	}
	nc, sc := iter.Pull(fromChan)
	a, _ := nc()
	b, _ := nc()
	sc()
	fmt.Println(sums, a, b)
}
