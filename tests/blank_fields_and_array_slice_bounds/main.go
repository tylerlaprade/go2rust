// A struct literal does not set a blank field, which stays zero, though
// its element is evaluated (Go's test/fixedbugs/issue31546.go); and an
// array sliced out of range reports its length, as an array's bounds
// check does, not a capacity (test/fixedbugs/issue30116.go).
package main

import (
	"fmt"
	"reflect"
)

var x = struct{ a, _, c int }{1, 2, 3}

func two() int {
	fmt.Println("evaluated")
	return 2
}

func try(f func()) {
	defer func() { fmt.Println(recover()) }()
	f()
}

func main() {
	fmt.Println(x, reflect.ValueOf(x).Field(1).Int())
	y := struct{ a, _ int }{1, two()}
	fmt.Println(y)

	b := [3]int{1, 2, 3}
	i, j, k := 1, 4, 5
	try(func() { _ = b[i:j] })
	try(func() { _ = b[i:2:k] })
	p := &b
	try(func() { _ = p[j:] })
	s := b[:2]
	try(func() { _ = s[:j] })
}
