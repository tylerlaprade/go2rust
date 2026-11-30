// A struct's blank fields are left out of == and of its order as a map
// key, though a positional literal sets them, and a blank field of a type
// with no order, an array of floats, is no part of the key (#415).
package main

import "fmt"

type F [1]float64

type K struct {
	_  int
	ID int
}

type L struct {
	_    F
	Name string
	_    int
}

func main() {
	a := K{1, 2}
	b := K{3, 2}
	m := map[K]int{a: 1}
	fmt.Println(a == b, m[b], len(m))
	ls := map[L]int{{F{1}, "x", 1}: 1}
	ls[L{F{2}, "x", 2}]++
	fmt.Println(ls[L{Name: "x"}], len(ls), L{Name: "y"} == L{F{3}, "y", 4})
}
