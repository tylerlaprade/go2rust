package main

import "fmt"

type cell struct {
	n    int
	tags map[string]int
}

func (c *cell) hit(tag string) {
	if c.tags == nil {
		c.tags = map[string]int{}
	}
	c.tags[tag]++
	c.n++
}

type toggle bool

func (t *toggle) flip() {
	*t = !*t
}

type board struct {
	rows [2][2]toggle
}

func main() {
	grid := make([][2]toggle, 2)
	grid[1][0].flip()
	fmt.Println(bool(grid[0][0]), bool(grid[1][0]), bool(grid[1][1]))

	lists := [][]toggle{{false, false}, {false}}
	lists[0][1].flip()
	fmt.Println(bool(lists[0][0]), bool(lists[0][1]), bool(lists[1][0]))

	var square [2][2]toggle
	square[0][1].flip()
	fmt.Println(bool(square[0][0]), bool(square[0][1]))

	b := &board{}
	b.rows[1][1].flip()
	fmt.Println(bool(b.rows[1][0]), bool(b.rows[1][1]))

	cells := make([][2]cell, 1)
	cells[0][1].hit("a")
	cells[0][1].hit("a")
	fmt.Println(cells[0][1].n, cells[0][1].tags["a"], len(cells[0][0].tags))

	var deep [2][2]cell
	deep[1][0].hit("b")
	fmt.Println(deep[1][0].n, deep[1][0].tags["b"], deep[0][0].n)
}
