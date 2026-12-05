package main

import "fmt"

// a, b := m[1], m[2] takes each entry's value as a := m[1] does: a slice's
// header, sharing its array; a map's handle; a defined map or slice, which
// shares its map or array. Assigning the variable leaves the entry alone.

type Set map[string]bool
type Path []string

func main() {
	sets := map[int]Set{1: {"x": true}}
	paths := map[int]Path{1: {"a"}}
	plain := map[int][]int{1: {7, 8}}
	nested := map[string]map[string]int{"a": {"n": 1}}
	a, b := sets[1], sets[2]
	c, d := paths[1], paths[2]
	e, f := plain[1], plain[2]
	g, h := nested["a"], nested["b"]
	fmt.Println(a, b, c, d, e, f, g, h, len(b), d == nil, h == nil)
	a["y"] = true
	e[0] = 70
	g["m"] = 2
	fmt.Println(sets[1], plain[1], nested["a"])
	c = append(c, "z")
	e = nil
	a = nil
	fmt.Println(paths[1], c, plain[1], e == nil, sets[1], a == nil)
}
