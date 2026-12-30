package main

import "fmt"

type none struct{}

type pair struct {
	n     int
	empty struct{}
}

func give() struct{} { return struct{}{} }

func take(e struct{}, n int) int { return n }

func main() {
	var n none
	l := []struct{}{{}, {}}
	l = append(l, struct{}{})
	var one struct{}
	l[0] = one
	l[1] = give()
	var three [3]struct{}
	var nothing []struct{}
	p := pair{n: 2}
	p.empty = l[2]
	n = none{}
	fmt.Println(len(l), len(three), len(nothing), one == l[0], n == none{}, p.n, take(p.empty, 7))
	for i := range l {
		fmt.Println(i)
	}
}
