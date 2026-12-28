package main

import (
	"fmt"
	"runtime"
	"sort"
)

func calls() {
	pcs := make([]uintptr, 40)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	for {
		frame, more := frames.Next()
		if frame.Function == "runtime.main" {
			break
		}
		fmt.Println(" ", frame.Function, frame.Line)
		if !more {
			break
		}
	}
}

func plain() {
	var f func(int)
	f = func(n int) {
		if n > 0 {
			f(n - 1)
			return
		}
		calls()
	}
	f(3)
}

func deferring() {
	var f func(int) int
	f = func(n int) (depth int) {
		defer func() { depth++ }()
		if n > 0 {
			return f(n - 1)
		}
		calls()
		return 0
	}
	fmt.Println(f(3))
}

func throughOthers() {
	var f func(int) bool
	f = func(n int) bool {
		if n == 0 {
			calls()
			return true
		}
		values := []int{2, 1}
		sort.Slice(values, func(i, j int) bool {
			if n > 0 {
				k := n
				n = 0
				return f(k - 1)
			}
			return false
		})
		return true
	}
	f(2)
}

func taking[T any](v T) {
	var f func(int, T)
	f = func(n int, v T) {
		if n > 0 {
			f(n-1, v)
			return
		}
		calls()
	}
	f(2, v)
}

func both() {
	var even, odd func(int) bool
	even = func(n int) bool { return n == 0 || odd(n-1) }
	odd = func(n int) bool {
		if n == 1 {
			calls()
		}
		return n != 0 && even(n-1)
	}
	fmt.Println(even(4))
}

func deferred() {
	var f func(int)
	f = func(n int) {
		if n > 0 {
			defer f(n - 1)
		} else {
			calls()
		}
	}
	f(2)
}

func main() {
	plain()
	deferring()
	throughOthers()
	taking("text")
	both()
	deferred()
}
