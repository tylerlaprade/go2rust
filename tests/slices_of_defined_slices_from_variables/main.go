// A slice or array literal of a defined slice type's elements, []Row{r1,
// r2}, copies each variable's slice header: the elements share the rows'
// backing arrays, as in Go.
package main

import "fmt"

type Row []int

type Grid []Row

type Board struct {
	rows [2]Row
}

func main() {
	r1 := Row{1, 2}
	r2 := Row{3}
	rows := []Row{r1, r2}
	g := Grid{r1, r2}
	b := Board{rows: [2]Row{r2, r1}}
	r1[0] = 9
	g[1][0] = 7
	fmt.Println(rows, g, b.rows, len(g), r2)
	more := []Row{rows[0], g[1], b.rows[1]}
	more[0][1] = 5
	fmt.Println(more, r1)
}
