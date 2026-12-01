package main

import (
	"fmt"

	"example.com/deparraylitg/dep"
)

// A literal of a defined array type of another package is that package's
// newtype over the array, as a literal of the program's own is.

type corners [2]int

func origin() corners { return corners{0, 0} }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	g := dep.Grid{{1, 2}, {3, 4}}
	var z dep.Grid
	r := dep.Row{1, 2, 3}
	fmt.Println(g, z, r, g[1][0], len(r))

	g[0][1] = 9
	h := g
	h[1][1] = 7
	fmt.Println(g, h, g == h, z == dep.Grid{})
	fmt.Println(dep.Sum(r), dep.Sum(dep.Row{4, 5, 6}), dep.Identity(), dep.Identity().Trace())
	r.Bump()
	fmt.Println(r)

	p := dep.Path{{1, 2}, {3, 4}}
	q := dep.Path{dep.Point{5, 6}}
	fmt.Println(p, q, p[1].Y, dep.Show(q))

	two := dep.Pair{{1, 2, 3}, dep.Row{4, 5, 6}}
	fmt.Println(two, two[1][2])

	ls := dep.Labels{{"a"}, {"b"}}
	fmt.Println(ls, ls[0])

	for i, row := range g {
		fmt.Println(i, row)
	}
	rows := []dep.Row{{7, 8, 9}, r}
	m := map[string]dep.Row{"k": {1, 1, 1}}
	fmt.Println(rows, m)
	ptr := &dep.Row{2, 2, 2}
	ptr.Bump()
	fmt.Println(*ptr, ptr[0])
	// A call's result prints too, of either package.
	fmt.Println(origin(), dep.Identity())
}
