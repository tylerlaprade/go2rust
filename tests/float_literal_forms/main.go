package main

import "fmt"

func main() {
	a := 1.
	b := .5
	c := 1.e3
	d := 2.E-2
	e := 0x1p-2
	f := 1_000.25
	g := 0o17
	h := 0b1011
	var i float32 = 3.e1
	j := 6.02214076e+23
	k := 0X1.8P1
	l := 1_0.5e1_0
	fmt.Println(a, b, c, d, e, f, g, h, i, j, k, l)
	fmt.Println(a+.25, 2*1.e1, []float64{1., .1, 1.e-1})
}
