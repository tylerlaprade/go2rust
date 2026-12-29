package main

import (
	"fmt"
)

func two(s string) (string, int) { return s + "!", len(s) }
func named(s string) (out string, n int) {
	out = s
	if n == 0 {
		n = 5
		return
	}
	return out + "x", n
}
func main() {
	a, n := two("q")
	_, m := two(a)
	a, k := named(a)
	b, _ := two(a)
	fmt.Println(a, n, m, k, b)
}
