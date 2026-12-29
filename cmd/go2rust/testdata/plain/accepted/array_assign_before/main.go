package main

import (
	"fmt"
)

func main() { a := [2]int{1, 0}; a[0], a[a[0]] = 0, 5; fmt.Println(a[0], a[1]) }
