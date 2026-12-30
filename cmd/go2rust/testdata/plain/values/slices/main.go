package main

import "fmt"

func main() {
	a := make([]int, 1, 3)
	a[0] = 4
	b := a[:3]
	p := &b[0]
	a = append(a, 7)
	fmt.Println(b[1], len(a), len(b), cap(a))
	b[1] = 9
	a = append(a, 6, 8)
	*p = 5
	fmt.Println(a[0], a[1], a[2], a[3], b[0], b[1], b[2], p == &a[0], p == &b[0])
}
