package main

import "fmt"

func main() { s := make([]int, 2); m := map[string]int{"i": 1}; s[m["i"]] += 5; fmt.Println(s[1]) }
