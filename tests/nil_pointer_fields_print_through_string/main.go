package main

import "fmt"

// A nil child is printed by the tree's own String method, as Go calls it
// even on a nil receiver.
type Node struct {
	Key         int
	Left, Right *Node
}

func (n *Node) String() string {
	if n == nil {
		return "."
	}
	return fmt.Sprintf("(%v %d %v)", n.Left, n.Key, n.Right)
}

func insert(n *Node, key int) *Node {
	if n == nil {
		return &Node{Key: key}
	}
	if key < n.Key {
		n.Left = insert(n.Left, key)
	} else {
		n.Right = insert(n.Right, key)
	}
	return n
}

type List struct {
	Val  string
	Next *List
}

func (l *List) String() string {
	if l == nil {
		return "end"
	}
	return l.Val + " -> " + l.Next.String()
}

func main() {
	var root *Node
	for _, k := range []int{5, 3, 8, 1} {
		root = insert(root, k)
	}
	fmt.Println(root)
	fmt.Println(root.Left.Right, root.Right)
	fmt.Printf("%v|%s\n", root.Left.Left.Left, root.Right.Left)
	s := fmt.Sprint(root.Left)
	fmt.Println(s)

	l := &List{"a", &List{"b", nil}}
	fmt.Println(l)
	fmt.Println(l.Next.Next)
	fmt.Printf("[%v]\n", l.Next)
}
