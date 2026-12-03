package main

import (
	"fmt"
	"strings"
)

// Pointer methods that copy their receiver into a local and test the
// local for nil run for a nil receiver, called directly or by fmt.
type Node struct {
	Val  int
	Next *Node
}

func (n *Node) String() string {
	var parts []string
	for c := n; c != nil; c = c.Next {
		parts = append(parts, fmt.Sprint(c.Val))
	}
	return "[" + strings.Join(parts, " ") + "]"
}

func (n *Node) Len() int {
	count := 0
	cur := n
	for cur != nil {
		count++
		cur = cur.Next
	}
	return count
}

func (n *Node) Sum() (total int) {
	for p := n; p != nil; p = p.Next {
		total += p.Val
	}
	return
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var empty *Node
	fmt.Println(empty.String(), empty.Len(), empty.Sum())
	list := &Node{1, &Node{2, &Node{3, nil}}}
	fmt.Println(list.String(), list.Len(), list.Sum(), list.Next.Next.Next.Len())
	fmt.Println(list, empty)
}
