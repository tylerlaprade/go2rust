package main

import (
	"fmt"
)

func main() {
	l := []int{5: 1, 2, 1: 9}
	fmt.Println(len(l), l[5], l[6], l[1], l[0])
}
