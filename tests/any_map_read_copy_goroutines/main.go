package main

import "fmt"

// An interface{} value read out of a map, by w := m[k] or w, ok := m[k],
// is a copy: a later assignment to w leaves the map entry alone (#412).
// A struct holding a channel puts every value in a lock.

type T struct{ ch chan int }

type S struct{ v any }

func main() {
	vals := map[string]any{"a": T{make(chan int)}, "b": 2, "c": "s"}
	w := vals["a"]
	w = 3
	_, ok := vals["a"].(T)
	fmt.Println(w, ok)

	x := vals["b"]
	x = "changed"
	fmt.Println(x, vals["b"])

	var y any
	y = vals["c"]
	y = 1.5
	fmt.Println(y, vals["c"])

	z, found := vals["b"]
	z = false
	fmt.Println(z, found, vals["b"])

	s := S{v: 1}
	q := s.v
	q = 9
	fmt.Println(q, s.v)

	list := []any{1, "two"}
	e := list[0]
	e = 10
	fmt.Println(e, list[0])
}
