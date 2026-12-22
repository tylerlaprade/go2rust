package main

import (
	"math/bits"
	"unicode/utf8"
)

func main() {
	println(bits.OnesCount(255), utf8.RuneLen('é'))
}
