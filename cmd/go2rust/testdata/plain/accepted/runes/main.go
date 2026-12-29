package main

import (
	"fmt"
)

func main() {
	s := "aé漢"
	for i, r := range s {
		fmt.Println(i, r, r == 'é', r+1)
	}
	for i := range s {
		fmt.Println(i)
	}
	for _, r := range s + "z" {
		fmt.Println(r)
	}
	n := 0
	for range s {
		n++
	}
	for _, r := range "lit" {
		n += int(r)
	}
	fmt.Println(n)
}
