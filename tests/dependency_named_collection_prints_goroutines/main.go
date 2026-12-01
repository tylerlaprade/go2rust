package main

import (
	"fmt"

	"example.com/depnamedprintg/dep"
)

// A defined slice, array or map type of another package prints from an
// interface through its Display, as one of the program's own does.

type mine []dep.Item

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	var a any = dep.Names{"a", "b"}
	fmt.Println(a)
	fmt.Println(any(dep.Scores{"x": 1, "w": 2}))
	fmt.Println(any(dep.Items{{N: 1}, {N: 2}}), any(dep.Tagged{1, 2}), any(&dep.Names{"p"}))
	it := dep.Item{N: 3}
	fmt.Println(any(dep.Ptrs{&it}) != nil)
	fmt.Println(dep.Hidden(), any(mine{{N: 7}}), any(dep.ByName{"k": {N: 8}}))
	var none any = dep.Names(nil)
	fmt.Println(none)
	var g dep.Grid
	g[0][1] = 5
	fmt.Printf("%v %s %d\n", a, a, any(g))
}
