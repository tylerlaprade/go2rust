package main

import (
	"fmt"
)

type kind string

const first = iota

func name(n int, s string) string {
	switch s {
	case "a", "b":
		return "ab"
	case s + "":
		break
	}
	switch {
	case n > 5:
		return "big"
	case n == first:
		return "first"
	default:
		return s
	}
}
func main() {
	k := kind("w")
	switch k {
	case "w":
		fmt.Println("w", len(k), string(k)+"e")
	}
	fmt.Println(name(9, "z"), name(0, "z"), name(1, "z"), name(1, "b"))
}
