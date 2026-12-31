package main

import "fmt"

const i = 5
const v = 6

type c int

func main() {
	m := map[string]int{"a": 1}
	x, ok := m["a"]
	fmt.Println(x, ok, i, v, int(c(3)))
	for n, r := range "ab" {
		fmt.Println(n, r)
	}
}
