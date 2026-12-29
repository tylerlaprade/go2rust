package main

import "fmt"

func main() { m := map[int]int{1: 2, 2: 1}; m[m[1]] += m[m[2]]; fmt.Println(m[1], m[2]) }
