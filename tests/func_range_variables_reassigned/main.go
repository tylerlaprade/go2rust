// The value variable of a range over a slice of funcs reassigned in the
// loop, h = twice(h) or f = func(...) {...}: the variable takes the new
// func, and the slice's element keeps its own.
package main

import (
	"fmt"
	"strings"
)

type H func(int) int

type Middleware func(H) H

func twice(h H) H { return func(x int) int { return h(h(x)) } }

func logged(name string, log *[]string) Middleware {
	return func(next H) H {
		return func(x int) int {
			*log = append(*log, name)
			return next(x)
		}
	}
}

func main() {
	hs := []H{func(x int) int { return x + 1 }, func(x int) int { return x * 3 }}
	for _, h := range hs {
		h = twice(h)
		fmt.Print(h(2), " ")
	}
	fmt.Println(hs[0](0), hs[1](1))

	fs := []func(string) string{
		func(s string) string { return s + "!" },
		strings.ToUpper,
	}
	for i, f := range fs {
		if i == 0 {
			f = func(s string) string { return "<" + s + ">" }
		}
		fmt.Print(f("a"), " ")
	}
	fmt.Println(fs[0]("b"), fs[1]("b"))

	var log []string
	mws := []Middleware{logged("outer", &log), logged("inner", &log)}
	for _, h := range hs {
		for i := len(mws) - 1; i >= 0; i-- {
			h = mws[i](h)
		}
		fmt.Print(h(5), " ")
	}
	fmt.Println(strings.Join(log, ","))
}
