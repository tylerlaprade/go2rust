package main

import (
	"fmt"
)

func main() {
	for i, r := range "éx𝄞" {
		fmt.Println(i, r)
	}
}
