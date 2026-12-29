package main

import (
	"fmt"
)

func main() {
	s := "éx"
	for i, r := range s {
		fmt.Println(i, r)
	}
}
