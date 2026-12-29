package main

import "fmt"

func main() {
	m := map[int]int{1: 7}
	m[0] += m[1]
	m[1] = len(m)
	delete(m, 3)
	fmt.Println(m[0], m[1])
}
