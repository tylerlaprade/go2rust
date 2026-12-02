package main

import (
	"fmt"
	"strings"
)

// A variable named like one of the translation's temporaries is still the
// variable wherever it's read.

type T struct{ n int }

func (t *T) Read(other *T) int { return other.n }

func (t *T) Add(__result int) int {
	t.n += __result
	return t.n
}

func pick(__recv, __guard *T) int { return __recv.Read(__guard) }

// rebind sets its parameter in a closure, which boxes the parameter in a
// cell of its own.
func rebind(__p *T) int {
	func() { __p = nil }()
	if __p == nil {
		return -1
	}
	return __p.n
}

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	a := &T{1}
	__recv := &T{2}
	fmt.Println(a.Read(__recv), pick(a, __recv))
	__rhs := 5
	__rhs += a.Add(__rhs)
	const __n = 3
	fmt.Println(__rhs, a.n, __n)
	var __v any = __recv
	switch __x := __v.(type) {
	case *T:
		fmt.Println(__x.n)
	}
	f := func(__method_args int) int { return __method_args * __n }
	fmt.Println(f(2))
	for __i, __e := range []int{7, 8} {
		fmt.Println(__i, __e)
	}
	// Each name renamed gets a name of its own beside one taken already.
	__y := 1
	__y_ := 2
	u__y := 3
	fmt.Println(__y, __y_, u__y, rebind(a))
	// A reader named like one is scanned through. (Scanning a reader makes
	// any program a locked one, so only this variant has it.)
	__r := strings.NewReader("42 7")
	var n1, n2 int
	fmt.Fscan(__r, &n1, &n2)
	fmt.Println(n1 + n2)
}
