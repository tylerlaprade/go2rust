package main

import (
	"fmt"
)

type String int

func main() { var s string; fmt.Println(s, String(1) == 1) }
