package main

import (
	"fmt"
)

func shift(n int) uint8 { return 1 << n }
func main()             { fmt.Println(shift(-1)) }
