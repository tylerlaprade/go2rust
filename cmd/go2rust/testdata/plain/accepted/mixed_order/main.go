package main

import (
	"fmt"
)

func p(n int) int       { fmt.Println("p", n); return n }
func s(t string) string { fmt.Println("s", t); return t }
func main() {
	a := [3]int{p(1), p(2), p(3)}
	a[p(0)], a[p(1)] = a[p(1)], a[p(0)]
	fmt.Println(a[0], a[1], p(4)+p(5)*p(6))
	t := s("a") + s("b") + s("c")
	m := map[string]int{s("k"): p(7), s("l"): p(8)}
	fmt.Println(t, m[s("k")], p(1) == 1 || p(2) == 2, p(1) == 2 && p(3) == 3)
	for i := p(0); i < p(2); i++ {
		fmt.Println(i)
	}
	for range p(2) {
		fmt.Println("r")
	}
}
