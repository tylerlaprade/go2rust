package main

import "fmt"

func main() { m := map[string]int{"x": 1}; delete(m, "x"); fmt.Println(len(m)) }
