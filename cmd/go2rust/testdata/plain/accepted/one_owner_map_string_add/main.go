package main

import "fmt"

func main() { m := map[int]string{1: "a", 2: "b"}; m[1] += m[2]; fmt.Println(m[1], m[2]) }
