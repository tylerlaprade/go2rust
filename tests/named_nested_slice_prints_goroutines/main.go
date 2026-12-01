package main

import "fmt"

// A defined slice of slices prints row by row, from an interface too.

type rows [][]string

type grid [2][]int

type flags [][]bool

type table struct {
	Name string
	Rows rows
}

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	var x any = rows{{"a"}, nil, {"b", "c"}}
	fmt.Println(x)
	r := rows{{"d"}, {"e", "f"}}
	fmt.Println(r, len(r), r[1][0])
	g := grid{nil, {4, 5}}
	fmt.Println(g, any(g), any(flags{{true}, {false, true}}))
	fmt.Printf("%v %s\n", x, x)
	t := table{"t", rows{{"x"}}}
	fmt.Println(t)
	fmt.Printf("%+v\n", t)
	var none rows
	fmt.Println(any(none), none == nil)
	if back, ok := x.(rows); ok {
		fmt.Println(back[2][1])
	}
}
