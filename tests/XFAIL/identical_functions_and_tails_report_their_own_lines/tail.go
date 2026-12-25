package main

import (
	"fmt"
	"runtime"
)

//go:noinline
func chain(skip int) {
	pcs := make([]uintptr, 30)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	for {
		f, more := frames.Next()
		if len(f.Function) > 5 && f.Function[:5] == "main." {
			fmt.Print(f.Function, ":", f.Line, " ")
		}
		if !more {
			break
		}
	}
	fmt.Println(skip)
}

//go:noinline
func outer(n int) { middle(n + 1) }

//go:noinline
func middle(n int) { chain(n + 1) }

//go:noinline
func count(n int) {
	if n == 0 {
		chain(n)
		return
	}
	count(n - 1)
}

//go:noinline
func even(n int) bool {
	if n == 0 {
		chain(n)
		return true
	}
	return odd(n - 1)
}

//go:noinline
func odd(n int) bool {
	if n == 0 {
		return false
	}
	return even(n - 1)
}

type speaker interface{ speak(n int) }
type dog struct{ name string }
type box struct{ dog }

//go:noinline
func (d dog) speak(n int) { chain(n) }

//go:noinline
func say(s speaker, n int) { s.speak(n) }

//go:noinline
func apply(f func(int), n int) { f(n) }

//go:noinline
func sum(n int, acc int) int {
	if n < 0 {
		chain(n)
		return acc
	}
	return sum(n-1, acc+n)
}

func tails(n int) {
	outer(n)
	count(3)
	even(4)
	say(dog{"a"}, n)
	say(&box{dog{"b"}}, n)
	apply(chain, n)
	apply(dog{"c"}.speak, n)
	fmt.Println(sum(3, 0))
}
