// reflect.Value.Clear, from Go 1.21: it empties a map and zeroes a
// slice's elements, as the clear builtin does (Go's issue59411).
package main

import (
	"fmt"
	"reflect"
)

type pair struct {
	a int
	b string
}

func main() {
	m := map[string]int{"a": 1, "b": 2}
	reflect.ValueOf(m).Clear()
	fmt.Println(len(m), m)
	s := []pair{{1, "x"}, {2, "y"}}
	reflect.ValueOf(s).Clear()
	fmt.Println(len(s), s)
	defer func() { fmt.Println("recovered:", recover()) }()
	reflect.ValueOf(3).Clear()
}
