package main

import "fmt"

func main() { m := map[int]Price{1: 4}; m[1] += 2; fmt.Println(int(m[1])) }

type Price int
