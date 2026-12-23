// A value method called through a nil pointer by Go's wrapper for the
// pointer type's method set, from an interface or a method expression,
// panics with runtime.panicwrap's message (Go's
// test/fixedbugs/issue19040.go). Called directly, it is the nil
// dereference.
package main

import (
	"fmt"
	"runtime"
)

type T int

func (t T) F() int { return int(t) }

type I interface{ F() int }

func try(name string, f func()) {
	defer func() {
		r := recover()
		_, isRuntime := r.(runtime.Error)
		fmt.Printf("%s: %v (runtime.Error: %v)\n", name, r, isRuntime)
	}()
	f()
}

func main() {
	var p *T
	seven := T(7)
	values := []I{p, &seven}
	try("interface", func() { values[0].F() })
	try("method expression", func() { (*T).F(p) })
	try("direct", func() { p.F() })
	fmt.Println(values[1].F(), (*T).F(&seven))
}
