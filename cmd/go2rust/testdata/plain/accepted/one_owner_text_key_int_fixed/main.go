package main

import "fmt"

func main() { m := map[string]int{"a": 1}; k := "a"; m[k] += 2; fmt.Println(m[k]) }
