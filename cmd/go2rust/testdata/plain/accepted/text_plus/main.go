package main

import (
	"fmt"
)

type T struct{ s string }

func g(s string) string { return s + s }
func main() {
	a, b := "x", "y"
	c := a + b + a + "z" + g(a+b)
	c += c
	c += a + "q"
	t := T{a + b}
	t.s += t.s + a
	l := []string{a, b, a + b}
	d := l[0] + l[1] + l[2]
	e := "k" + a
	fmt.Println(a, b, c, t.s, d, e, l[0], "p"+b, (a+b)+(b+a))
}
