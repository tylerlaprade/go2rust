package main

import "fmt"

func main() { m := map[int]int{1: 2}; m[m[1]] += len(m); fmt.Println(m[2], len(m)) }
