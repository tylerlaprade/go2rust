package main

import (
	"fmt"
)

func div(x, y int8) int8 { return x / y }
func main()              { fmt.Println(div(-128, -1)) }
