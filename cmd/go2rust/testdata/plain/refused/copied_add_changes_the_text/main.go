package main

import (
	"fmt"
)

var s = "a"

func more() string {
	s = "b"
	return "c"
}

func main() {
	s += more()
	fmt.Println(s)
}
