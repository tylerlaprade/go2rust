package main

import (
	"fmt"
	"strings"
)

// A method called on m[k] runs on the entry's value: a defined map or
// slice, as a struct or an array, also for a key that is missing.

type Set map[string]bool

func (s Set) Has(k string) bool { return s[k] }

type Path []string

func (p Path) Join() string { return strings.Join(p, "/") }

type P struct{ X int }

func (p P) Double() int { return p.X * 2 }

type Vec [2]int

func (v Vec) Sum() int { return v[0] + v[1] }

func main() {
	sets := map[int]Set{1: {"x": true}}
	paths := map[string]Path{"a": {"u", "b"}}
	ps := map[string]P{"a": {3}}
	vs := map[int]Vec{1: {1, 2}}
	fmt.Println(sets[1].Has("x"), sets[2].Has("x"))
	fmt.Println(paths["a"].Join(), paths["z"].Join() == "")
	fmt.Println(ps["a"].Double(), ps["z"].Double())
	fmt.Println(vs[1].Sum(), vs[9].Sum())
}
