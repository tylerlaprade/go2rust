package main

import (
	"fmt"
)

func main() {
	s := "héllo"
	l := []string{s, "b"}
	n := len(s) - 1
	fmt.Println(len(s), len(s+s), len(l[0]), n, len(s) == 6, -len(s), len("abc")*len(l))
	var f float64 = float64(len(s)) / 2
	fmt.Println(f == 3)
}
