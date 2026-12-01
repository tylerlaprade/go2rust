package main

import "fmt"

type gauge int

type item int

type items []item

type grid [2]int

// Package-level pointers: an interface holds the pointer such a variable
// holds, not the variable, and a defined collection is read through the
// pointer (#538).
var (
	current   *gauge
	shown     *items
	board     *grid
	unsetSpot *gauge
)

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	g := gauge(4)
	current = &g
	var x any = current
	p, ok := x.(*gauge)
	fmt.Println(ok, x == any(&g), *p, p == &g)
	*p = 5
	fmt.Println(g, *current)

	var n any = unsetSpot
	_, isGauge := n.(*gauge)
	fmt.Println(isGauge, n == any((*gauge)(nil)), n != nil)

	its := items{1, 2}
	shown = &its
	fmt.Println(len(*shown), (*shown)[1])
	all := []any{current, shown, current}
	fmt.Println(len(all), all[1].(*items) == shown, all[0] == all[2])

	gr := grid{7, 8}
	board = &gr
	fmt.Println((*board)[1], (*board)[0]+(*board)[1])
}
