package main

import (
	"fmt"
)

type T struct{ s string }
type age int

func main() {
	m := map[int]string{}
	n := map[bool]age{true: 3}
	o := map[int64]float64{5: 1.5}
	p := map[rune]int{'a': 1}
	fmt.Println(len(m), m[1] == "", n[true] == 3, n[false] == 0, o[5] == 1.5, p['a'], p['b'])
	for k, v := range n {
		fmt.Println(k, int(v))
	}
	for k := range p {
		fmt.Println(k)
	}
	for range p {
		fmt.Println("one")
	}
}
