package main

import (
	"errors"
	"fmt"
)

func divide(n, m int) (int, error) {
	fmt.Println("divide", n, m)
	if m == 0 {
		return 0, errors.New("zero")
	}
	return n / m, nil
}

func pick() int {
	fmt.Println("pick")
	return 1
}

func main() {
	list := []int{2}
	_, _ = divide(list[0], pick())
}
