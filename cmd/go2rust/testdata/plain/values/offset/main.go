package main

import "fmt"

func main() {
	a := []int{1, 2, 3, 4}
	b := a[1:3]
	c := b
	p := &b[1]
	c[0]++
	i := 0
	b[i] += 2
	fmt.Println(*p, p == &a[2], p == &c[0], a[1], cap(c))
}
