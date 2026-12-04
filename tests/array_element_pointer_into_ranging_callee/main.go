package main

import "fmt"

// &grid[i] of an array of defined arrays, passed to a function that ranges
// over the pointer it gets, in an assignment, a call argument and a
// statement of its own (#650).

type Row [4]int

func sum(r *Row) int {
	n := 0
	for _, v := range r {
		n += v
	}
	return n
}

func scale(r *Row, k int) {
	for i := range r {
		r[i] *= k
	}
}

type Grid [3]Row

func main() {
	var grid [2]Row
	grid[1][2] = 5
	grid[0][0] = 1
	total := sum(&grid[1])
	fmt.Println(total, sum(&grid[0]))

	scale(&grid[1], 3)
	fmt.Println(grid, sum(&grid[1]))

	var g Grid
	for i := range g {
		g[i][i] = i + 1
		scale(&g[i], 10)
	}
	fmt.Println(g, sum(&g[2]))
}
