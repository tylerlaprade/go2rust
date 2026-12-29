package main

import (
	"fmt"
)

func main() {
	a, b := "x", "y"
	l := []string{a}
	m := map[string]string{"k": a}
	fmt.Println(a == b, a != "x", "x" == a, a < b, a < "x", "x" <= a, a+b > "xx", "a"+a == l[0], l[0] == m["k"], l[0] >= m["z"], m["k"] < "z", m["k"] == a)
}
