package main

import "fmt"

type Grid [3][3]int

func fill(g *[4]int) {
	for i := range g {
		g[i] = i * i
	}
}

func main() {
	var a [4]int
	p := &a
	fill(p)
	fmt.Println(len(p), cap(p), a, p[2])
	for i, v := range p {
		if v > 1 {
			fmt.Print(i, ":", v, " ")
		}
	}
	fmt.Println()
	var g Grid
	gp := &g
	gp[1][1] = 5
	fmt.Println(len(gp), len(gp[0]), cap(gp[2]), g)
	s := p[1:3]
	s[0] = 100
	fmt.Println(a, len(s), cap(s))
	var nilp *[5]int
	fmt.Println(len(nilp), cap(nilp))
}
