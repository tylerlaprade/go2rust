package main

import (
	"fmt"

	"example.org/p_result_from_another_package/half"
)

func main() {
	h, err := half.Of(10)
	fmt.Println(h, err == nil, half.Quarter(12), half.Quarter(3))
}
