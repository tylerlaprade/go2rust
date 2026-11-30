// A type defined over another defined array, slice or map type holds what
// that type holds, the array's, the slice's or the map's cell, and converts
// to and from it: an array by copying it, a slice or a map by sharing it
// (#393).
package main

import "fmt"

type row [2]int

type copied row

type names []string

type moreNames names

type counts map[string]int

type moreCounts counts

func main() {
	c := copied{1, 2}
	c[1] = 5
	fmt.Println(c, len(c))
	r := row(c)
	r[0] = 9
	fmt.Println(r, c)
	n := moreNames{"a"}
	n = append(n, "b")
	fmt.Println(n, len(n), names(n))
	m := moreCounts{"x": 1}
	m["y"] = 2
	cm := counts(m)
	cm["z"] = 3
	fmt.Println(m, len(m), cm["y"])
}
