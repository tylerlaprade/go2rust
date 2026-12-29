package main

import "fmt"

func main() { m := make(map[int]int); by := 2; m[by] += 1; fmt.Println(by, m[2], m[1]) }
