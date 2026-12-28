package main

import (
	"fmt"
	"os"
	"strconv"
)

type node struct {
	name     string
	parent   *node
	children []*node
}

func (n *node) add(name string) *node {
	c := &node{name: name, parent: n}
	n.children = append(n.children, c)
	return c
}

func (n *node) depth() int {
	if n.parent == nil {
		return 0
	}
	return 1 + n.parent.depth()
}

func once(i int) int {
	root := &node{name: "root"}
	depth := 0
	for range 9 {
		c := root.add("child")
		for range 10 {
			depth += c.add("leaf").depth()
		}
	}
	return depth
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	for i := range n {
		total += once(i)
	}
	fmt.Println(total)
}
