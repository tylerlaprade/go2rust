package main

import (
	"fmt"
)

type T struct {
	s string
	n int
}
type N struct{ n int }
type M [2]string

func main() {
	a := [3]T{1: {"b", 2}}
	b := [3]N{2: {4}}
	var c [2]T
	var d [2]N
	var e [2][2]string
	var f M
	f[1] = "m"
	g := [2]M{1: f}
	h := []T{1: {"h", 1}}
	fmt.Println(a[1].s, a[0].n, b[2].n, c[1].s == "", d[1].n, e[1][1]+"e", g[1][1], h[0].s, h[1].s, f == g[1], b == [3]N{})
}
