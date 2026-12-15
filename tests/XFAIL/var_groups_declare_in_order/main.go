package main

import (
	"fmt"
	"strings"
)

type pass struct{ Pkg map[string]int }

func lookup(pkg map[string]int, name string) []int {
	if v, ok := pkg[name]; ok {
		return []int{v}
	}
	return nil
}

// The specs of one var group are declarations one after another: each
// value is computed after the variables before it are declared, and may
// use them (x/tools' tests analyzer declares so).
func names(p *pass, fn string) (string, string, []int) {
	var (
		ex    = strings.TrimPrefix(fn, "Example")
		elems = strings.SplitN(ex, "_", 3)
		ident = elems[0]
		objs  = lookup(p.Pkg, ident)
	)
	return ex, ident, objs
}

func main() {
	fmt.Println(names(&pass{Pkg: map[string]int{"Foo": 7}}, "ExampleFoo_bar_baz"))
	var (
		x = 1
		y = x + 1
		z = []int{x, y, x + y}
	)
	fmt.Println(x, y, z)
}
