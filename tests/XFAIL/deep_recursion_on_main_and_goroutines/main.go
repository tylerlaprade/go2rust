package main

import "fmt"

type Node struct {
	Val  int
	Next *Node
}

func sumList(n *Node) int {
	if n == nil {
		return 0
	}
	return n.Val + sumList(n.Next)
}

func depth(n int) int {
	if n == 0 {
		return 0
	}
	return 1 + depth(n-1)
}

func main() {
	var head *Node
	for i := 0; i < 100000; i++ {
		head = &Node{Val: i % 7, Next: head}
	}
	fmt.Println(sumList(head))
	done := make(chan int)
	go func() { done <- depth(50000) }()
	fmt.Println(<-done)
}
