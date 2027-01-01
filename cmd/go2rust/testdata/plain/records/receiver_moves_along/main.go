package main

import "fmt"

type node struct {
	value int
	next  *node
}

func (n *node) last() *node {
	for n.next != nil {
		n = n.next
	}
	return n
}

func (n *node) depth() int {
	depth := 1
	for n.next != nil {
		n = n.next
		depth++
	}
	return depth
}

func (n *node) sum() int {
	total := n.value
	for n.next != nil {
		n = n.next
		total += n.value
	}
	return total
}

func (n *node) second() int {
	if n.next == nil {
		return -1
	}
	n = n.next
	return n.value
}

func main() {
	list := &node{1, &node{2, &node{3, nil}}}
	fmt.Println(list.last().value, list.depth(), list.sum(), list.second(), list.value)
	fmt.Println(list.last().depth(), list.last().second())
}
