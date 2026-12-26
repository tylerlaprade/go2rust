package main

import (
	"fmt"
	"math/bits"
)

func main() {
	defer func() { fmt.Println(recover()) }()
	fmt.Println(bits.Div64(1, 2, 0))
}
