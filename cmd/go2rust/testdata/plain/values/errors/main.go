package main

import (
	"errors"
	"fmt"
)

var negative = errors.New("negative")

func twice(n int) int { return n * 2 }

func read(n int) (int, error) {
	if n < 0 {
		return twice(n), negative
	}
	return twice(n), nil
}

func checked(n int) (int, error) {
	v, err := read(n)
	if err != nil {
		return v, fmt.Errorf("read: %w", err)
	}
	return v, nil
}

func main() {
	for _, n := range []int{3, -2} {
		v, err := checked(n)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, negative))
			continue
		}
		fmt.Println(v)
	}
}
