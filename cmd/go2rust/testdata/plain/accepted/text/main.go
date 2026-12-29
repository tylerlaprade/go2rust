package main

import (
	"fmt"
)

func main() { fmt.Printf("%5s %-5s %5v %5t %+05d %05d %% {%v}\n", "ñ", "界", false, true, -3, 4, 7) }
