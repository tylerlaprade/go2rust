// An empty literal of an array of arrays of structs, grid := [3][3]Cell{},
// is a grid of zero structs, as var grid [3][3]Cell is; nothing in the
// literal names Cell, so its rows are written with their type.
package main

import "fmt"

type Cell struct {
	Mark  string
	Count [2]int
}

type Row [2]Cell

func main() {
	grid := [3][3]Cell{}
	grid[1][1].Mark = "X"
	grid[0][2].Count[1] = 5
	row := grid[1]
	row[1].Mark = "copy"
	fmt.Println(grid[1][1].Mark, row[1].Mark, grid[0][2].Count, len(grid))

	cube := [2][2][2]Cell{}
	cube[1][0][1].Mark = "deep"
	fmt.Printf("%+v\n", cube[1][0])

	rows := [2]Row{}
	rows[0][1].Count[0] = 7
	fmt.Println(rows)
}
