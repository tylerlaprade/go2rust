package main

import (
	"example.com/refactored/first"
	"example.com/refactored/second"
)

func main() {
	println(first.Add(2, 3), second.Double(4))
}
