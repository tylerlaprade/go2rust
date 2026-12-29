package main

import (
	"fmt"
)

func k(s string) string { return s }
func main() {
	m := map[string]string{"xy": "1", "k": "2"}
	a, b := "x", "y"
	fmt.Println(m[a+b], m[k("k")], m[m["none"]], len(m[a+b]))
	n := map[int]bool{3: true}
	fmt.Println(n[3], n[len(a)+2], n[4])
	v, ok := m[a+b]
	w, no := n[4]
	fmt.Println(v, ok, w, no)
}
