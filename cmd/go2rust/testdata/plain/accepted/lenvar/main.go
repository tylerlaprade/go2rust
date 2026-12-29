package main

import (
	"fmt"
)

func index() int { return 1 }
func main()      { a := [1][2]int{}; n := index(); fmt.Println(len(a[n])) }
