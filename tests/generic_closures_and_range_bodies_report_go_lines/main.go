package main

import (
	"fmt"
	"runtime"
	"strings"
)

func trace() string {
	pcs := make([]uintptr, 64)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	var b strings.Builder
	for {
		f, more := frames.Next()
		if strings.HasPrefix(f.Function, "main.") {
			fmt.Fprintf(&b, " %s:%d", f.Function, f.Line)
		}
		if !more {
			return b.String()
		}
	}
}

type pair[A, B any] struct {
	a A
	b B
}

//go:noinline
func apply[T any](v T, n int) {
	f := func() { fmt.Println(trace()) }
	f()
	defer func() { fmt.Println("deferred", trace()) }()
	func() {
		defer func() { fmt.Println("recovered", recover(), trace()) }()
		var s []int
		s[n]++
	}()
	fmt.Println(any(v) != nil)
}

//go:noinline
func (p pair[A, B]) method(n int) {
	defer func() { fmt.Println("recovered", recover(), trace()) }()
	for i := range func(yield func(int) bool) { yield(n) } {
		fmt.Println(i, trace())
		panic("in a range")
	}
}

func run_defers_panicking(n int) {
	defer func() { fmt.Println("recovered", recover(), trace()) }()
	panic(n)
}

func main() {
	apply(1, 5)
	apply(func() {}, 5)
	apply(func(int, string) (int, error) { return 0, nil }, 5)
	apply(func(func(int) bool) {}, 5)
	apply(struct{ f func() }{}, 5)
	pair[func(), func(int) int]{}.method(3)
	pair[int, int]{}.method(3)
	run_defers_panicking(3)
}
