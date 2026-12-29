package main

import (
	"fmt"
)

func main() {
	var a [2000000]int
	a[5] = 7
	b := a
	fmt.Println(b[5], a[6])
}
