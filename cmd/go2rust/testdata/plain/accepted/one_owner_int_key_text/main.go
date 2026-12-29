package main

import "fmt"

func main() { m := map[int]string{0: "x"}; m[1] += m[0]; m[1] += m[1]; fmt.Println(m[1]) }
