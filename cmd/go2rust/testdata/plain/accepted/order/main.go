package main

import (
	"fmt"
)

func f(i int) int { fmt.Println(i); return i }
func main()       { a := [1]int{}; a[f(0)] = f(1) }
