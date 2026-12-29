package main

import (
	"fmt"
)

func f(v int) int { return v + 1 }
func main() {
	m := map[string]int{"a": 1}
	v, ok := m["a"]
	i := 3
	c := "xy"
	for i, c := range c {
		fmt.Println(i, c)
	}
	if v, ok := m["b"]; !ok {
		fmt.Println(v)
	}
	fmt.Println(v, ok, i, f(v))
}
