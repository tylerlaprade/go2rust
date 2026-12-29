package main

import "fmt"

func main() {
	m := map[int]int{1: 1}
	for k, v := range m {
		m := make(map[int]int)
		m[k] = v + 2
		fmt.Println(m[k])
	}
	fmt.Println(m[1])
}
