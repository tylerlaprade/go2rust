package main

import (
	"fmt"
	"strings"
)

var name = "é"

var loud = shout("ü")

func shout(s string) string { return strings.ToUpper(s) }

func main() {
	fmt.Println(shout(name), shout("a"), loud)
}
