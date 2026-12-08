package main

import "fmt"

type Addr struct{ Zip int }

type Node struct {
	Val      int
	Children [2]*Node
}

func count(xs []*Addr) int {
	n := 0
	for _, x := range xs {
		if x != nil {
			n++
		}
	}
	return n
}

func main() {
	fmt.Println([]*Addr{nil}, len([]*Addr{nil, {1}}))
	fmt.Println([]*int{nil}, map[string]*Addr{"a": nil}, [2]*Addr{})
	fmt.Println(count([]*Addr{nil, {2}, nil}), []error{nil}, len([3]*Node{}))
	root := Node{Val: 1}
	fmt.Println(root.Children, root.Children[0] == nil)
	root.Children[1] = &Node{Val: 2}
	fmt.Println(root.Children[1].Val, root.Children[1].Children)
}
