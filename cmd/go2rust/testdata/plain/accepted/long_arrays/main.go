package main

import "fmt"

type small = uint8

func main() {
	var a [33]small
	var b [2][40]bool
	var c [33]rune
	var d [2][35]float64
	a[32]++
	b[1][39] = true
	c[1] = 'x'
	d[1][34] = 1
	fmt.Println(a[32], b[1][39], c[1], d[1][34] == 1, len(a), len(d[0]))
}
