package main

import (
	"errors"
	"fmt"
)

func check(n int) error {
	if n > 1 {
		return errors.New("big")
	}
	return nil
}

func pick() int {
	fmt.Println("pick")
	return 1
}

func main() {
	list := []int{2}
	if err := check(0); err != nil {
		fmt.Println(err)
	} else if list[0] > pick() {
		fmt.Println("more")
	}
}
