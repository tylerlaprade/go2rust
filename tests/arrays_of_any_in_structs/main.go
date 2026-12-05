package main

import "fmt"

// An [N]any is copied as Go copies an array, each element as an interface
// value is: in a struct that is copied, in an assignment and in a range,
// which ranges over a copy. A struct prints the array's elements as the
// values they hold.

type grid struct {
	cells [3]any
	name  string
}

func main() {
	var a [3]any
	a[1] = "x"
	b := a
	b[0] = 1
	fmt.Println(a, b, len(a))

	g := grid{name: "g"}
	g.cells[2] = 1.5
	h := g
	h.cells[0] = "x"
	fmt.Println(g.cells, h.cells)
	fmt.Println(g, h)
	fmt.Printf("%v %+v\n", g, h)

	xs := []any{g, h.name}
	fmt.Println(xs...)
	for i, v := range h.cells {
		h.cells[2] = "changed"
		fmt.Print(i, ":", v, " ")
	}
	fmt.Println(h.cells[2])
}
