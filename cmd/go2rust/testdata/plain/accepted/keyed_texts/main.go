package main

import (
	"fmt"
)

func main() {
	l := []string{2: "a"}
	a := [4]string{1: "b"}
	for i, s := range l {
		fmt.Println(i, s, a[i], len(l))
	}
}
