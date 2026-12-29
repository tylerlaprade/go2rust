package main

import (
	"fmt"
)

type S struct{ n int }

func main() { a := [1]S{{1}}; b := a; b[0].n++; fmt.Println(a[0].n, b[0].n) }
