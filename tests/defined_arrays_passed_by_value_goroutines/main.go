package main

import "fmt"

// A value of a defined array type passed to a method, Grid{10, 20, 30} as
// g.Plus's argument, and packed into a variadic parameter, total(g, h), is
// a copy. The literal was passed without the cell the parameter is, and
// the variables were moved out of their cells; neither built. The
// goroutine makes the program use thread-safe cells.

type Grid [3]int

func (g Grid) Sum() int {
	s := 0
	for _, v := range g {
		s += v
	}
	return s
}

func (g Grid) Plus(o Grid) Grid {
	var r Grid
	for i := range g {
		r[i] = g[i] + o[i]
	}
	o[0] = -1
	return r
}

func (g *Grid) Set(i, v int) { g[i] = v }

func (g Grid) Equal(o Grid) bool { return g == o }

func total(gs ...Grid) int {
	t := 0
	for i := range gs {
		gs[i][0] = 100
		t += gs[i].Sum()
	}
	return t
}

func plus(a, b Grid) Grid { return a.Plus(b) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	g := Grid{1, 2, 3}
	h := g.Plus(Grid{10, 20, 30})
	h.Set(0, 7)
	k := plus(Grid{1, 1, 1}, Grid{2, 2, 2})
	z := Grid{5, 5, 5}
	fmt.Println(g, h, h.Sum(), k, plus(k, z), k.Plus(z), z)
	fmt.Println(total(g, h, Grid{}), g, h, g == Grid{1, 2, 3}, g.Equal(Grid{1, 2, 3}), h.Equal(g))
}
