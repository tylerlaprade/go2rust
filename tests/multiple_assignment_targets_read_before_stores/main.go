// Go reads the operands of the places a multiple assignment stores to
// before any store: a target's pointer, slice, map, key or index that the
// same assignment assigns is its old value.
package main

import "fmt"

type node struct {
	v    int
	next *node
}

func list(n int) *node {
	var head *node
	for i := n; i > 0; i-- {
		head = &node{i, head}
	}
	return head
}

func show(n *node) string {
	s := ""
	for ; n != nil; n = n.next {
		s += fmt.Sprint(n.v, " ")
	}
	return s
}

func reverse(head *node) *node {
	var prev *node
	cur := head
	for cur != nil {
		prev, cur, cur.next = cur, cur.next, prev
	}
	return prev
}

type pt struct{ x, y int }

func main() {
	fmt.Println(show(reverse(list(5))))

	i := 0
	s := []int{10, 20, 30}
	i, s[i] = 2, 99
	fmt.Println(i, s)

	k := "a"
	m := map[string]int{}
	k, m[k] = "b", 1
	fmt.Println(k, m)

	a, b := &pt{1, 2}, &pt{3, 4}
	p := a
	p, p.x = b, 100
	fmt.Println(*a, *b, *p)

	q := a
	q, *q = b, pt{7, 8}
	fmt.Println(*a, *b)

	arr := [3]int{}
	j := 1
	j, arr[j] = 0, 5
	fmt.Println(j, arr)

	t := s
	s, s[0] = []int{0, 0}, -1
	fmt.Println(s, t)
}
