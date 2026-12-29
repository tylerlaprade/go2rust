package main

import (
	"fmt"
)

func negative(x float64) bool { return 1/(-x) < 0 }
func main()                   { fmt.Println(negative(0)) }
