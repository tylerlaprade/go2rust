package main

import (
	"fmt"
)

func main() { i := 0; a := [2]int{}; i, a[i] = 1, 7; fmt.Println(i, a[0], a[1]) }
