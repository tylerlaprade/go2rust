package main

import (
	"fmt"
	"strings"
)

func line(count int) string { return strings.Repeat("a", count) }

func main() {
	fmt.Println("before")
	fmt.Println(line(-1))
}
