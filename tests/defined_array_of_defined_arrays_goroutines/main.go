package main

import "fmt"

// A defined array whose cells are another defined array type, Grid of
// Pairs and Board of Rows, builds its literals of the cell type, prints,
// copies, compares and ranges as Go does (#402).
// A goroutine sends a Grid first, so every value lives in a lock.

type Point struct{ X int }

type Pair [2]Point

type Grid [2]Pair

type Row [3]int

type Board [2]Row

type Cube [2]Board

func sum(b Board) int {
	t := 0
	for _, r := range b {
		for _, v := range r {
			t += v
		}
	}
	return t
}

func main() {
	done := make(chan Grid)
	go func() { done <- Grid{} }()
	fmt.Println(<-done)
	g := Grid{Pair{{1}, {2}}, Pair{{3}, {4}}}
	fmt.Println(g, g[1][0].X)
	g[0][1].X = 20
	h := g
	h[0][0].X = 10
	fmt.Println(g, h, len(g), len(g[0]))

	b := Board{Row{1, 2, 3}, {4, 5, 6}}
	b[1][2] = 60
	fmt.Println(b, sum(b), b[1])
	var c Cube
	c[1] = b
	c[1][0][0] = 100
	fmt.Println(c, b[0][0])
	for i, row := range b {
		fmt.Println(i, row, row[0])
		row[0] = 99
	}
	fmt.Println(b[0][0], b[1][0])
	fmt.Printf("%v %d\n", b, b)

	fmt.Println(g[0], g[1][1])
	g[1] = Pair{{7}, {8}}
	fmt.Println(g)
	rows := []Row{{1, 1, 1}, {2, 2, 2}}
	for _, r := range rows {
		r[0] = 9
		fmt.Print(r, " ")
	}
	fmt.Println(rows)
	type Holder struct {
		G Grid
		B Board
	}
	hd := Holder{G: g, B: b}
	hd.G[0][0].X = -1
	fmt.Println(hd.G, g[0][0].X, hd.B[1])
	boards := map[string]Board{"b": b}
	fmt.Println(boards["b"][0], len(boards))
	b2 := b
	fmt.Println(b2 == b, b2[0] == b[0])
	b2[0][0] = 0
	fmt.Println(b2 == b)
}
