package main

import (
	calc "example.org/p_packages/arithmetic"
	"fmt"
)

func main() {
	fmt.Println(calc.Square(3), calc.Value{N: 5}.N)
}
