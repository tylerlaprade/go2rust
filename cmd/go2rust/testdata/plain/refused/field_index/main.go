package main

import (
	"fmt"
)

type T struct{ i int }

func main() { a := [2]int{}; s := T{1}; s.i, a[s.i] = 0, 5; fmt.Println(a[0], a[1]) }
