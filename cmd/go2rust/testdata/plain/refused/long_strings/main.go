package main

import (
	"fmt"
)

func main() { var a [33]string; a[32] = "x"; fmt.Println(a[32]) }
