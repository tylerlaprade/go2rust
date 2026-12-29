package main

import "fmt"

func main() { by := 4; old := 7; m := map[int]int{4: 5}; m[by] += old; fmt.Println(m[4], old, by) }
