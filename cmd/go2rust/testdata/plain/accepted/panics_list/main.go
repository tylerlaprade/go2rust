package main

import (
	"fmt"
)

func main() {
	l := []string{"a"}
	n := -1
	fmt.Println("before")
	fmt.Println(l[n+len(l)], l[n])
}
