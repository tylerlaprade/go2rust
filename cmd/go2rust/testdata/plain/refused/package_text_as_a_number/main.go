package main

import (
	"fmt"
	"strconv"
)

var bad = "1\x01"

func read(s string) {
	n, err := strconv.Atoi(s)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func main() {
	read(bad)
	read("x")
}
