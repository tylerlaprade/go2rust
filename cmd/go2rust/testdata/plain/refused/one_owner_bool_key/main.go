package main

import "fmt"

func main() {
	m := make(map[bool]int)
	m[len(m) == 0] += 1
	m[len(m) == 0] += len(m)
	fmt.Println(len(m), m[true], m[false])
}
