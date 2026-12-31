package main

import (
	"fmt"
)

type cell struct {
	name    string
	visited bool
}

func visit(c *cell, before cell) {
	c.visited = true
	fmt.Println(before.name, before.visited)
}

func main() {
	c := &cell{"a", false}
	visit(c, *c)
}
