package main

import (
	"fmt"
)

type S struct{ s string }

func main() { x := S{"x"}; y := x; y.s = "y"; fmt.Println(x.s, y.s) }
