package main

import (
	"fmt"
)

func rem(x, y int8) int8 { return x % y }
func main()              { fmt.Println(rem(-128, -1)) }
