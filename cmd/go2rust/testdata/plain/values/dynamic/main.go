package main

import (
	"fmt"
	"os"
)

func main() {
	n := len(os.Args)
	a := make([]int, 1, n)
	b := a[:n]
	p := &b[0]
	a = append(a, 7)
	*p = 8
	fmt.Println(a[0], b[0], b[n-1], len(a), p == &a[0])
}
