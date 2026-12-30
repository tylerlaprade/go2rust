package main

import (
	"errors"
	"fmt"
	"strconv"
)

func main() {
	name := "initial"
	fmt.Printf("Name? ")
	count, err := fmt.Scanln(&name)
	fmt.Println(count, err, name)
	n := uint(42)
	for i := 0; i < 6; i++ {
		size, problem := fmt.Scan(&n)
		fmt.Println(size, problem, n, errors.Is(problem, strconv.ErrRange), errors.Is(problem, strconv.ErrSyntax))
	}
	k, last := fmt.Scanln()
	fmt.Println(k, last)
}
