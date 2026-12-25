package main

import (
	"fmt"
	"runtime"
)

type seq = func(yield func(int) bool)

func try(name string, f func()) {
	defer func() {
		r := recover()
		if e, ok := r.(runtime.Error); ok {
			r = "runtime.Error " + e.Error()
		}
		fmt.Println(name, "->", r)
	}()
	f()
	fmt.Println(name, "finished")
}

func guarded(yield func(int) bool, v int) (ok bool) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("  recovered", r)
		}
	}()
	return yield(v)
}

func stubborn(n int) seq {
	return func(yield func(int) bool) {
		for i := range n {
			fmt.Println("  yield", i, guarded(yield, i))
		}
	}
}

func swallows(yield func(int) bool) {
	defer func() { fmt.Println("  swallowed", recover()) }()
	yield(1)
	yield(2)
}

func honest(n int) seq {
	return func(yield func(int) bool) {
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}

func found(s seq, want int) (at int, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("found: %v", r)
		}
	}()
	for i := range s {
		if i == want {
			return i, nil
		}
	}
	return -1, nil
}

func plain(s seq) int {
	for i := range s {
		if i == 1 {
			return i
		}
	}
	return -1
}

func main() {
	try("break then more", func() {
		for i := range stubborn(4) {
			fmt.Println(" body", i)
			if i == 1 {
				break
			}
		}
	})
	try("panic then more", func() {
		for i := range stubborn(4) {
			fmt.Println(" body", i)
			if i == 1 {
				panic("in body")
			}
		}
	})
	try("continue then swallow", func() {
		for i := range swallows {
			if i == 1 {
				continue
			}
			panic(fmt.Sprint("body ", i))
		}
	})
	fmt.Println(found(stubborn(3), 1))
	fmt.Println(found(honest(3), 1))
	fmt.Println(found(honest(3), 7))
	try("plain", func() { fmt.Println(plain(honest(3))) })
	try("plain stubborn", func() { fmt.Println(plain(stubborn(3))) })

	try("nested", func() {
	outer:
		for i := range honest(4) {
			for j := range honest(4) {
				for k := range honest(4) {
					fmt.Println(" ", i, j, k)
					switch {
					case i == 0 && k == 1:
						continue outer
					case i == 1 && k == 0:
						break
					case i == 1 && k == 1:
						continue
					case i == 2 && j == 0:
						break outer
					}
					if k == 2 {
						break
					}
				}
				if j == 1 {
					break
				}
			}
		}
	})
	try("nested over a stubborn inner", func() {
	outer:
		for i := range honest(3) {
			for j := range stubborn(3) {
				if j == 1 {
					continue outer
				}
				fmt.Println(" ", i, j)
			}
		}
	})
	try("nested over a stubborn outer", func() {
	outer:
		for i := range stubborn(3) {
			for j := range honest(3) {
				if j == 1 && i == 1 {
					break outer
				}
				fmt.Println(" ", i, j)
			}
		}
	})
	try("a plain loop around", func() {
	outer:
		for i := range 3 {
			for j := range stubborn(3) {
				if j == 1 {
					if i == 1 {
						break outer
					}
					continue outer
				}
				fmt.Println(" ", i, j)
			}
		}
	})

	var kept func(int) bool
	try("kept", func() {
		k := 0
		defer func() { fmt.Println(" k", k) }()
		for k = range func(yield func(int) bool) { kept = yield; yield(5) } {
		}
		kept(9)
	})
	try("kept defined", func() {
		k := 0
		defer func() { fmt.Println(" k", k) }()
		for i := range func(yield func(int) bool) { kept = yield; yield(5) } {
			k = i
		}
		kept(9)
	})
	try("kept twice", func() { guarded(kept, 1); kept(2) })
	try("inside itself", func() {
		var again func(int) bool
		for i := range func(yield func(int) bool) { again = yield; yield(0) } {
			fmt.Println(" body", i)
			if i < 3 {
				again(i + 1)
			}
		}
	})
	try("no values", func() {
		n := 0
		for range func(yield func() bool) {
			for yield() {
			}
			yield()
		} {
			n++
			if n == 3 {
				fmt.Println(" three")
				break
			}
		}
	})
	try("two values", func() {
		for a, b := range func(yield func(int, string) bool) {
			defer func() { recover() }()
			yield(1, "x")
		} {
			panic(fmt.Sprint(a, b))
		}
	})
	try("deferred in the body", func() {
		for i := range swallows {
			defer fmt.Println(" deferred", i)
			if i == 2 {
				panic("second")
			}
		}
	})
	try("a literal in the body", func() {
		for i := range honest(3) {
			f := func() int {
				for j := range honest(5) {
					if j == 2 {
						return j * 10
					}
				}
				return 0
			}
			if i == 1 {
				break
			}
			fmt.Println(" ", i, f())
		}
	})
	try("goexit", func() {
		done := make(chan bool)
		go func() {
			defer close(done)
			for i := range honest(3) {
				if i == 1 {
					runtime.Goexit()
				}
				fmt.Println(" ", i)
			}
			fmt.Println("not reached")
		}()
		<-done
	})
	try("panic value kept", func() {
		for range honest(2) {
			panic("through")
		}
	})
}
